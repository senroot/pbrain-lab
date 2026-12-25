//! Tâche 6 — chemin d'écriture durci (`capture` / `promote`) (D10, D23).
//!
//! `capture` écrit une **proposition** dans `notes/proposals/` (jamais une note
//! active), avec un id généré par le serveur (jamais fourni par l'appelant), en
//! refusant toute traversée hors racine et tout secret (dont la valeur n'est
//! jamais persistée, §6.2). `promote` est une promotion humaine explicite
//! (jamais automatique, D10).

use std::path::{Component, Path, PathBuf};

use crate::notes::NoteType;
use crate::secrets::scan_secrets;

/// Erreurs du chemin d'écriture durci.
#[derive(Debug)]
pub enum CaptureError {
    /// Capture désactivé (D23 : désactivé par défaut).
    Disabled,
    /// Traversée de chemin refusée (ancre/proposition hors racine).
    PathTraversal,
    /// Secret détecté dans le corps : rien n'est écrit (§6.2).
    SecretDetected,
    /// Erreur d'E/S.
    Io,
}

impl std::fmt::Display for CaptureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CaptureError::Disabled => write!(f, "capture désactivé (D23)"),
            CaptureError::PathTraversal => write!(f, "traversée de chemin refusée (hors racine)"),
            CaptureError::SecretDetected => {
                write!(f, "secret détecté : rien n'est persisté (§6.2)")
            }
            CaptureError::Io => write!(f, "erreur d'E/S"),
        }
    }
}

impl std::error::Error for CaptureError {}

impl From<std::io::Error> for CaptureError {
    fn from(_: std::io::Error) -> Self {
        CaptureError::Io
    }
}

/// Convertit un texte en slug (minuscules, alphanumérique et `-`).
pub fn slugify(text: &str) -> String {
    text.to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect::<String>()
        .split('-')
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// Capture une proposition dans `notes/proposals/` (D10, D23).
///
/// Ordre des garde-fous : `enabled` sinon [`CaptureError::Disabled`] ;
/// traversée sinon [`CaptureError::PathTraversal`] ; secret sinon
/// [`CaptureError::SecretDetected`] (rien n'est écrit). L'id est généré par le
/// serveur (jamais fourni par l'appelant, D23).
pub fn capture_proposal(
    repo_root: &Path,
    ntype: NoteType,
    anchor_ref: &str,
    body: &str,
    enabled: bool,
) -> Result<PathBuf, CaptureError> {
    if !enabled {
        return Err(CaptureError::Disabled);
    }
    if is_traversal(anchor_ref) {
        return Err(CaptureError::PathTraversal);
    }
    if !scan_secrets(body).is_empty() {
        return Err(CaptureError::SecretDetected);
    }

    let type_str = note_type_str(ntype);
    let timestamp = chrono::Utc::now().format("%Y%m%d%H%M%S%3f");
    let id = format!("{}-{}", slugify(&type_str), timestamp);
    let created = chrono::Utc::now().format("%Y-%m-%d").to_string();

    // Périmètre : répertoire parent du fichier ancré (minItems 1 requis).
    let file_part = anchor_ref.split('#').next().unwrap_or(anchor_ref);
    let scope_path = {
        let parent = Path::new(file_part).parent();
        match parent {
            Some(p) if !p.as_os_str().is_empty() => p.to_string_lossy().to_string(),
            _ => file_part.to_string(),
        }
    };

    let content = render_proposal(&id, &type_str, &created, &scope_path, anchor_ref, body)?;
    let proposals_dir = repo_root.join("notes").join("proposals");
    std::fs::create_dir_all(&proposals_dir)?;
    let path = proposals_dir.join(format!("{id}.md"));
    std::fs::write(&path, content)?;
    Ok(path)
}

/// Promut une proposition de `notes/proposals/` vers `notes/` (promotion
/// humaine explicite, jamais automatique, D10).
pub fn promote_proposal(repo_root: &Path, proposal_name: &str) -> Result<PathBuf, CaptureError> {
    if is_traversal(proposal_name) {
        return Err(CaptureError::PathTraversal);
    }
    let src = repo_root.join("notes").join("proposals").join(proposal_name);
    let dst = repo_root.join("notes").join(proposal_name);
    if !src.is_file() {
        return Err(CaptureError::Io);
    }
    if dst.exists() {
        // EEXIST : aucun variant dédié dans `CaptureError` (enum gelé par le
        // plan) ; `Io` est le plus proche. Refuse tout écrasement silencieux
        // d'une note déjà présente dans `notes/` (chemin d'écriture durci).
        return Err(CaptureError::Io);
    }
    std::fs::rename(&src, &dst)?;
    Ok(dst)
}

/// Refus : composant `..` ou chemin absolu (traversée hors racine).
fn is_traversal(text: &str) -> bool {
    let file_part = text.split('#').next().unwrap_or(text);
    let path = Path::new(file_part);
    if path.is_absolute() {
        return true;
    }
    path.components()
        .any(|c| matches!(c, Component::ParentDir))
}

/// Sérialisation snake_case d'un [`NoteType`] (ex. `Gotcha` → `"gotcha"`).
fn note_type_str(ntype: NoteType) -> String {
    serde_json::to_value(&ntype)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}

/// Rend le contenu complet d'une proposition (frontmatter YAML + corps).
///
/// Seuls les champs **requis** du schéma D21 sont écrits
/// (`additionalProperties: false`) ; le statut est `needs_review` (divergence
/// #2) et l'ancre `on_change: request_review` (divergence #5).
fn render_proposal(
    id: &str,
    type_str: &str,
    created: &str,
    scope_path: &str,
    anchor_ref: &str,
    body: &str,
) -> Result<String, CaptureError> {
    use serde_yaml::{Mapping, Value};
    let mut front = Mapping::new();
    front.insert(ys("id"), ys(id));
    front.insert(ys("type"), ys(type_str));
    front.insert(ys("status"), ys("needs_review"));
    front.insert(ys("created"), ys(created));
    let mut scope = Mapping::new();
    scope.insert(ys("paths"), Value::Sequence(vec![ys(scope_path)]));
    front.insert(ys("scope"), Value::Mapping(scope));
    let mut anchor = Mapping::new();
    anchor.insert(ys("anchor_kind"), ys("file"));
    anchor.insert(ys("ref"), ys(anchor_ref));
    anchor.insert(ys("on_change"), ys("request_review"));
    front.insert(ys("anchors"), Value::Sequence(vec![Value::Mapping(anchor)]));

    let yaml = serde_yaml::to_string(&Value::Mapping(front)).map_err(|_| CaptureError::Io)?;
    let yaml = yaml.strip_suffix('\n').unwrap_or(&yaml);
    Ok(format!("---\n{yaml}\n---\n\n{body}"))
}

/// Construit une `Value::String` YAML.
fn ys(s: &str) -> serde_yaml::Value {
    serde_yaml::Value::String(s.to_string())
}
