//! Tâche 7 — shim MCP `search_evidence` (lecture seule, D22).
//!
//! Cœur **pur et testable** du shim : un serveur MCP n'exposant qu'un seul
//! outil `search_evidence`, qui délègue à la logique pure de la Tâche 5
//! (`search_evidence` + `envelope_to_json`). L'adaptateur de transport
//! (JSON-RPC stdio fait main, ou `rmcp`) est une « couche fine » posée au-dessus
//! de ce cœur — voir Ruling Z : `rmcp` 3.17.0 n'expose ni type `Server` ni
//! `tool_count()` synchrone (`list_tools` est async et exige un
//! `RequestContext`), le repli sanctionné par le plan s'applique donc.
//!
//! **Aucun outil d'écriture** (D22) : surface MVP = `search_evidence` seul.

use std::path::PathBuf;

use serde_json::{json, Value};

/// Description prompt de l'outil (§5.11) : quand appeler, quand escalader.
///
/// Contenu équivalent à la description de Qwen B.3 (traduite, même sens) :
/// appeler *avant* de modifier du code non familier ; ne remplace pas la
/// lecture du code ; escalader vers un humain si ancre cassée ou note périmée.
pub const TOOL_SCHEMA: &str = "Retrieve anchored, re-verified project knowledge (decisions, conventions, gotchas) with a freshness proof. Call BEFORE modifying code in an unfamiliar area, to ground edits in verified notes. Does NOT replace reading the code: open the cited files before editing. Escalate to a human when an anchor is broken or a note is stale.";

/// Erreurs du shim.
#[derive(Debug)]
pub enum ShimError {
    /// Outil inconnu : D22 fige la surface MVP à `search_evidence` seul.
    UnknownTool(String),
}

impl std::fmt::Display for ShimError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ShimError::UnknownTool(name) => write!(f, "outil inconnu : {name}"),
        }
    }
}

impl std::error::Error for ShimError {}

/// Serveur MCP minimal : un seul outil `search_evidence` (lecture seule, D22).
///
/// Ne détient que le nécessaire au cœur pur (noms d'outils + racines de
/// recherche) ; les métadonnées d'outil (`TOOL_SCHEMA`, schéma d'entrée) sont
/// accessibles via les fonctions publiques de ce module pour l'adaptateur fin.
#[derive(Debug, Clone)]
pub struct McpServer {
    tool_names: Vec<String>,
    repo_root: PathBuf,
    notes_dir: PathBuf,
}

impl McpServer {
    /// Nombre d'outils exposés (D22 : exactement un).
    pub fn tool_count(&self) -> usize {
        self.tool_names.len()
    }

    /// Délègue l'appel d'outil à la logique pure de la Tâche 5 (lecture seule).
    ///
    /// Mapping des arguments MCP → [`crate::search::search_evidence`] :
    /// `paths` → `query_paths` ; `query` → `symbol` (Tâche 5 n'a pas de
    /// paramètre texte libre ; `symbol` est l'ancre la plus proche) ;
    /// `budget_bytes` → `budget_bytes`. `repo_root`/`notes_dir` sont ceux du
    /// serveur (défauts : répertoire courant et `notes`).
    pub fn call_tool(&self, name: &str, arguments: &Value) -> Result<Value, ShimError> {
        if !self.tool_names.iter().any(|t| t == name) {
            return Err(ShimError::UnknownTool(name.to_string()));
        }
        let query = arguments.get("query").and_then(Value::as_str);
        let paths: Option<Vec<String>> = arguments
            .get("paths")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(Value::as_str).map(String::from).collect());
        let budget_bytes = arguments
            .get("budget_bytes")
            .and_then(Value::as_u64)
            .unwrap_or(8000) as usize;

        let response = crate::search::search_evidence(
            &self.repo_root,
            &self.notes_dir,
            paths.as_deref(),
            query,
            budget_bytes,
        );
        Ok(crate::search::envelope_to_json(&response))
    }
}

/// Construit le serveur MCP avec le seul outil `search_evidence` (D22).
///
/// `repo_root`/`notes_dir` par défaut : répertoire courant et `notes` ;
/// l'adaptateur de transport (couche fine, Tâche 8 / DoD) peut les surcharger
/// via [`build_mcp_server_with_roots`].
pub fn build_mcp_server() -> McpServer {
    build_mcp_server_with_roots(PathBuf::from("."), PathBuf::from("notes"))
}

/// Construit le serveur MCP pointé vers un dépôt réel (`repo_root`/`notes_dir`).
///
/// Utilisé par l'adaptateur de transport stdio (`mcp_stdio`) pour que
/// `search_evidence` lise les notes du dépôt ciblé par le CLI.
pub fn build_mcp_server_with_roots(repo_root: PathBuf, notes_dir: PathBuf) -> McpServer {
    McpServer {
        tool_names: vec!["search_evidence".to_string()],
        repo_root,
        notes_dir,
    }
}

/// Taille en octets de la description + du schéma d'entrée (proxy D22 :
/// ≤ 2400 octets ≈ 600 tokens ; tokenizer réel en CI phase 3).
pub fn tool_schema_bytes() -> usize {
    TOOL_SCHEMA.len() + search_evidence_input_schema().to_string().len()
}

/// Schéma JSON (JSON Schema) des arguments d'entrée de `search_evidence`.
pub fn search_evidence_input_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "query": { "type": "string", "description": "Search term (symbol or scope)." },
            "paths": {
                "type": "array",
                "items": { "type": "string" },
                "description": "Scope paths to filter by."
            },
            "budget_bytes": { "type": "integer", "description": "Response byte budget." }
        },
        "required": ["query"]
    })
}
