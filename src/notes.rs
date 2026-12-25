//! Tâche 1 — modèle de note + validation de schéma (D21).
//!
//! La note `note-v0.1` est décrite par `contracts/note.schema.json` (enums
//! **fermés** D21). Ce module la parse (frontmatter YAML + corps Markdown), la
//! valide contre le schéma, et charge un dossier de notes.
//!
//! Le schéma JSON est la source de vérité ; ce ne sont pas les structs Rust qui
//! la définissent. La validation passe par `jsonschema` (Draft 2020-12).

use std::path::Path;

use serde::{Deserialize, Serialize};

/// Schéma JSON D21 de la note (`note-v0.1`), gelé à la compilation.
const NOTE_SCHEMA: &str = include_str!("../contracts/note.schema.json");

/// Erreurs de lecture ou de validation d'une note.
#[derive(Debug)]
pub enum NoteError {
    /// Erreur d'E/S (fichier illisible, dossier absent).
    Io(std::io::Error),
    /// Frontmatter absent, YAML invalide, ou désérialisation impossible.
    Parse(String),
    /// Rejet par le schéma JSON D21 ; contient la liste des erreurs de validation.
    Schema(Vec<String>),
}

impl std::fmt::Display for NoteError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NoteError::Io(e) => write!(f, "erreur d'E/S : {e}"),
            NoteError::Parse(e) => write!(f, "parsing impossible : {e}"),
            NoteError::Schema(errs) => write!(
                f,
                "note rejetée par le schéma D21 :\n  - {}",
                errs.join("\n  - ")
            ),
        }
    }
}

impl std::error::Error for NoteError {}

impl From<std::io::Error> for NoteError {
    fn from(e: std::io::Error) -> Self {
        NoteError::Io(e)
    }
}

/// Type de note — enum **fermé** D21 (divergence #1 : `gotcha`, jamais `trap`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteType {
    Decision,
    Convention,
    Invariant,
    Gotcha,
    Recipe,
    Boundary,
    Command,
}

/// Statut de la note — enum **fermé** D21 (divergence #2 : `needs_review`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NoteStatus {
    Active,
    NeedsReview,
    Conflict,
    Superseded,
    Archived,
}

/// Kind d'ancre — enum **fermé** D21 (divergence #3 : pas `multi` ni `test`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorKind {
    File,
    Signature,
    BodyNormalized,
}

/// Action déclenchée au changement d'ancre — enum **fermé** D21
/// (divergence #5 : `request_review`, jamais `review`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OnChange {
    Inform,
    RequestReview,
    BlockCi,
    Withdraw,
}

/// Kind d'un check **statique** — enum fermé D21 (exécuter une commande est un
/// check CI/humain, pas serveur).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CheckKind {
    TestExists,
    SymbolExists,
    ImportForbidden,
    DependencyRule,
    ManifestEntry,
    ManualReview,
}

/// Périmètre d'application d'une note (`scope.paths`, requis par D21).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scope {
    pub paths: Vec<String>,
}

/// Check statique optionnel attaché à une note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Check {
    pub kind: CheckKind,
}

/// Ancre : pointe vers un fichier ou un symbole, avec sa normalisation `norm-v0`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Anchor {
    pub anchor_kind: AnchorKind,
    #[serde(rename = "ref")]
    pub r#ref: String,
    #[serde(default)]
    pub normalizer: Option<String>,
    pub on_change: OnChange,
    #[serde(default)]
    pub hash: Option<String>,
}

/// Note pbrain (`note-v0.1`, D21). Champs requis : `id`, `type`, `status`,
/// `created`, `scope.paths`, `anchors` ; le reste est optionnel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub id: String,
    #[serde(rename = "type")]
    pub ntype: NoteType,
    pub status: NoteStatus,
    pub created: String,
    pub scope: Scope,
    pub anchors: Vec<Anchor>,
    #[serde(default)]
    pub owner: Option<String>,
    #[serde(default)]
    pub review_by: Option<String>,
    #[serde(default)]
    pub check: Option<Check>,
    #[serde(default)]
    pub derived_from: Option<serde_yaml::Value>,
}

/// Sépare le frontmatter YAML (entre `---`) du corps Markdown.
fn split_frontmatter(content: &str) -> Result<(&str, &str), NoteError> {
    let rest = content.strip_prefix("---\n").ok_or_else(|| {
        NoteError::Parse("frontmatter absent : le fichier doit commencer par `---`".into())
    })?;
    let close = rest.find("\n---").ok_or_else(|| {
        NoteError::Parse("frontmatter non terminé : `---` de fermeture manquant".into())
    })?;
    let frontmatter = &rest[..close];
    let after = &rest[close + "\n---".len()..];
    let body = after.strip_prefix('\n').unwrap_or(after);
    Ok((frontmatter, body))
}

/// Convertit récursivement une `serde_yaml::Value` en `serde_json::Value`.
fn yaml_to_json(value: &serde_yaml::Value) -> serde_json::Value {
    match value {
        serde_yaml::Value::Null => serde_json::Value::Null,
        serde_yaml::Value::Bool(b) => serde_json::Value::Bool(*b),
        serde_yaml::Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                serde_json::Value::Number(serde_json::Number::from(i))
            } else if let Some(f) = n.as_f64() {
                serde_json::Number::from_f64(f)
                    .map(serde_json::Value::Number)
                    .unwrap_or(serde_json::Value::Null)
            } else {
                serde_json::Value::Null
            }
        }
        serde_yaml::Value::String(s) => serde_json::Value::String(s.clone()),
        serde_yaml::Value::Sequence(seq) => {
            serde_json::Value::Array(seq.iter().map(yaml_to_json).collect())
        }
        serde_yaml::Value::Mapping(map) => {
            let mut obj = serde_json::Map::new();
            for (k, v) in map {
                let key = match k {
                    serde_yaml::Value::String(s) => s.clone(),
                    other => yaml_to_json(&other).to_string(),
                };
                obj.insert(key, yaml_to_json(v));
            }
            serde_json::Value::Object(obj)
        }
        serde_yaml::Value::Tagged(t) => yaml_to_json(&t.value),
    }
}

/// Valide un frontmatter YAML brut contre le schéma JSON D21.
///
/// Renvoie `Ok(())` si la note respecte le contrat, sinon `Err` avec la liste
/// des erreurs de validation (chemin d'instance inclus, pour diagnostiquer).
pub fn validate_note(raw: &serde_yaml::Value) -> Result<(), Vec<String>> {
    let json = yaml_to_json(raw);
    let schema_value: serde_json::Value = serde_json::from_str(NOTE_SCHEMA)
        .map_err(|e| vec![format!("schéma note illisible : {e}")])?;
    let validator = jsonschema::validator_for(&schema_value)
        .map_err(|e| vec![format!("compilation du schéma impossible : {e}")])?;
    let errors: Vec<String> = validator
        .iter_errors(&json)
        .map(|e| format!("{} : {e}", e.instance_path()))
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(errors)
    }
}

/// Parse un fichier de note : frontmatter YAML + corps Markdown.
///
/// Valide d'abord le frontmatter contre le schéma D21, puis désérialise en
/// [`Note`]. Le corps Markdown n'est pas analysé en incrément 0.
pub fn parse_note(path: &Path) -> Result<Note, NoteError> {
    let content = std::fs::read_to_string(path)?;
    let (frontmatter, _body) = split_frontmatter(&content)?;
    let raw: serde_yaml::Value = serde_yaml::from_str(frontmatter)
        .map_err(|e| NoteError::Parse(format!("YAML frontmatter invalide : {e}")))?;
    validate_note(&raw).map_err(NoteError::Schema)?;
    let note: Note = serde_yaml::from_value(raw)
        .map_err(|e| NoteError::Parse(format!("désérialisation de la note impossible : {e}")))?;
    Ok(note)
}

/// Renvoie le corps Markdown d'un fichier de note (contenu après le frontmatter).
///
/// Ajouté pour la Tâche 5 (`search_evidence` a besoin du corps pour
/// [`crate::search::NoteHit::body`]) ; ne modifie aucun comportement existant.
pub fn note_body(path: &Path) -> Result<String, NoteError> {
    let content = std::fs::read_to_string(path)?;
    let (_frontmatter, body) = split_frontmatter(&content)?;
    Ok(body.to_string())
}

/// Charge toutes les notes `*.md` d'un dossier (non récursif).
///
/// Strict : si une note est invalide, l'ensemble échoue (mieux vaut surfacer
/// l'erreur que servir un sous-ensemble silencieux).
pub fn load_notes(dir: &Path) -> Result<Vec<Note>, NoteError> {
    let mut entries = std::fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(std::fs::DirEntry::path);
    let mut notes = Vec::new();
    for entry in entries {
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("md") {
            notes.push(parse_note(&path)?);
        }
    }
    Ok(notes)
}