//! Tâche 3 — Résolution d'ancre 3 étages (Exact / Moved / Changed / Missing / Ambiguous).
//!
//! Consomme la Tâche 2 (`normalize_file`, `normalize_signature`, `normalize_body`)
//! et le crate `ignore` (traversée gitignorée).
//!
//! Invariants :
//! - **Confinement racine** (Review Focus #1) : tout chemin sortant de `repo_root`
//!   (absolu, `..` fugitif, symlink vers l'extérieur) est refusé → `Missing`.
//! - **Ré-ancrage ambigu jamais appliqué** (D20/Q3) : plusieurs candidats →
//!   `Ambiguous`, sans suggestion automatique.
//! - `generated/` est exclu des cibles de déplacement.

use std::path::{Component, Path, PathBuf};

use ignore::WalkBuilder;

pub use crate::notes::AnchorKind;

/// Statut d'une ancre après résolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnchorStatus {
    /// Le symbole/fichier est à l'endroit ancré et le hash correspond (ou est absent).
    Exact,
    /// Le symbole a été déplacé : un seul candidat non ambigu trouvé ailleurs.
    Moved,
    /// Le symbole est à l'endroit ancré mais son contenu a changé.
    Changed,
    /// Le symbole/fichier n'existe plus où il fallait.
    Missing,
    /// Plusieurs emplacements candidats : aucun choix automatique (D20/Q3).
    Ambiguous,
}

/// Résultat de la résolution d'une ancre.
#[derive(Debug, Clone)]
pub struct AnchorResult {
    /// La ref d'ancre telle que fournie (`chemin` ou `chemin#symbole`).
    pub r#ref: String,
    /// Statut après résolution.
    pub status: AnchorStatus,
    /// Hash du contenu courant (si le contenu a été trouvé).
    pub current_hash: Option<String>,
    /// Hash attendu par la note (tel que passé).
    pub expected_hash: Option<String>,
    /// Suggestion : nouveau ref (`Moved`), même ref (`Changed`), `None` sinon.
    pub suggestion: Option<String>,
}

impl AnchorResult {
    /// Vrai seulement si l'ancre peut être servie telle quelle (`Exact`).
    pub fn serves_ok(&self) -> bool {
        self.status == AnchorStatus::Exact
    }
}

/// Parse `src` avec la grammaire Python ; `None` si le parseur échoue.
fn parse_python(src: &str) -> Option<tree_sitter::Tree> {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
        .ok()?;
    parser.parse(src, None)
}

/// Span `(start, end)` de la première définition de niveau racine dont le nom
/// vaut `symbol`, ou `None`. Décorateurs inclus dans le span (la définition
/// interne est ciblée par son nom).
fn find_definition(src: &str, symbol: &str) -> Option<(usize, usize)> {
    let tree = parse_python(src)?;
    let root = tree.root_node();
    let mut cursor = root.walk();
    for child in root.named_children(&mut cursor) {
        let def = match child.kind() {
            "function_definition" | "class_definition" => child,
            "decorated_definition" => match child.child_by_field_name("definition") {
                Some(inner) => inner,
                None => continue,
            },
            _ => continue,
        };
        if let Some(name_node) = def.child_by_field_name("name") {
            let name = &src[name_node.start_byte()..name_node.end_byte()];
            if name == symbol {
                return Some((def.start_byte(), def.end_byte()));
            }
        }
    }
    None
}

/// Résout un chemin relatif confiné à `root` (déjà canonique).
///
/// `Err(())` si le chemin fugace hors de la racine : absolu, `..` montant
/// au-dessus de la racine, ou symlink résolution vers l'extérieur
/// (Review Focus #1). Pour un chemin inexistant mais confinés lexicalement,
/// retourne le chemin joint non canonique (le appelant vérifie l'existence).
fn resolve_confined(root: &Path, rel: &str) -> Result<PathBuf, ()> {
    let rel_path = Path::new(rel);
    if rel_path.is_absolute() {
        return Err(());
    }
    let canonical_root = root.canonicalize().map_err(|_| ())?;
    let joined = root.join(rel_path);
    match joined.canonicalize() {
        Ok(canonical) => {
            if canonical.starts_with(&canonical_root) {
                Ok(canonical)
            } else {
                Err(())
            }
        }
        Err(_) => {
            // Chemin inexistant : contrôle lexical des `..` fugitifs.
            let mut depth: i32 = 0;
            for comp in rel_path.components() {
                match comp {
                    Component::Normal(_) => depth += 1,
                    Component::ParentDir => {
                        depth -= 1;
                        if depth < 0 {
                            return Err(());
                        }
                    }
                    _ => {}
                }
            }
            Ok(joined)
        }
    }
}

/// Cherche le symbole ailleurs dans le dépôt (étage 2), en excluant `generated/`
/// et le fichier ancré. Retourne les refs candidates (relatives à `root`).
fn search_symbol(root: &Path, symbol: &str, anchored: Option<&Path>) -> Vec<String> {
    let mut candidates = Vec::new();
    for entry in WalkBuilder::new(root).build() {
        let entry = match entry {
            Ok(e) => e,
            Err(_) => continue,
        };
        let path = entry.path();
        if path.components().any(|c| c.as_os_str() == "generated") {
            continue;
        }
        if path.extension().and_then(|s| s.to_str()) != Some("py") {
            continue;
        }
        if let Some(anchored) = anchored {
            if path == anchored {
                continue;
            }
        }
        let Ok(src) = std::fs::read_to_string(path) else {
            continue;
        };
        if find_definition(&src, symbol).is_some() {
            if let Ok(rel) = path.strip_prefix(root) {
                candidates.push(format!("{}#{}", rel.display(), symbol));
            }
        }
    }
    candidates
}

fn base_result(
    anchor_ref: &str,
    expected_hash: Option<&str>,
) -> AnchorResult {
    AnchorResult {
        r#ref: anchor_ref.to_string(),
        status: AnchorStatus::Missing,
        current_hash: None,
        expected_hash: expected_hash.map(|s| s.to_string()),
        suggestion: None,
    }
}

/// Ancre `file` (ou symbole non-Python) : hash de fichier, `Exact`/`Changed`/`Missing`.
fn resolve_file(
    anchored: &Path,
    expected_hash: Option<&str>,
    anchor_ref: &str,
) -> AnchorResult {
    let mut result = base_result(anchor_ref, expected_hash);
    let bytes = match std::fs::read(anchored) {
        Ok(b) => b,
        Err(_) => return result,
    };
    let current = crate::norm::normalize_file(&bytes);
    result.current_hash = Some(current.clone());
    match expected_hash {
        None => result.status = AnchorStatus::Exact,
        Some(exp) if exp == current => result.status = AnchorStatus::Exact,
        Some(_) => {
            result.status = AnchorStatus::Changed;
            result.suggestion = Some(anchor_ref.to_string());
        }
    }
    result
}

/// Étage 2 : le symbole n'est pas au lieu ancré → recherche ailleurs.
fn resolve_via_search(
    root: &Path,
    symbol: &str,
    anchored: Option<&Path>,
    expected_hash: Option<&str>,
    anchor_ref: &str,
) -> AnchorResult {
    let mut result = base_result(anchor_ref, expected_hash);
    let candidates = search_symbol(root, symbol, anchored);
    match candidates.len() {
        0 => result.status = AnchorStatus::Missing,
        1 => {
            result.status = AnchorStatus::Moved;
            result.suggestion = Some(candidates[0].clone());
        }
        _ => {
            // Aucun choix automatique (D20/Q3, Review Focus #5).
            result.status = AnchorStatus::Ambiguous;
        }
    }
    result
}

/// Ancre Python avec symbole : hash courant vs attendu, sinon étage 2.
fn resolve_symbol(
    root: &Path,
    anchored: &Path,
    symbol: &str,
    kind: AnchorKind,
    expected_hash: Option<&str>,
    anchor_ref: &str,
) -> AnchorResult {
    let src = match std::fs::read_to_string(anchored) {
        Ok(s) => s,
        Err(_) => return resolve_via_search(root, symbol, None, expected_hash, anchor_ref),
    };
    let range = match find_definition(&src, symbol) {
        Some(r) => r,
        None => {
            return resolve_via_search(root, symbol, Some(anchored), expected_hash, anchor_ref)
        }
    };
    let slice = &src[range.0..range.1];
    let current = match kind {
        AnchorKind::Signature => crate::norm::normalize_signature(slice, "python"),
        AnchorKind::BodyNormalized => crate::norm::normalize_body(slice, "python"),
        AnchorKind::File => Some(crate::norm::normalize_file(slice.as_bytes())),
    };
    let Some(current) = current else {
        // Normalisation impossible (inattendu pour Python) → étage 2.
        return resolve_via_search(root, symbol, Some(anchored), expected_hash, anchor_ref);
    };
    let mut result = base_result(anchor_ref, expected_hash);
    result.current_hash = Some(current.clone());
    match expected_hash {
        None => result.status = AnchorStatus::Exact,
        Some(exp) if exp == current => result.status = AnchorStatus::Exact,
        Some(_) => {
            result.status = AnchorStatus::Changed;
            result.suggestion = Some(anchor_ref.to_string());
        }
    }
    result
}

/// Résout une ancre par rapport à `repo_root`.
///
/// `anchor_ref` est `chemin` (ancre `file`) ou `chemin#symbole` (ancre
/// `signature`/`body_normalized`). Pour un symbole non-Python (ou une ancre
/// `file`), le hash du fichier est utilisé (`Exact`/`Changed`/`Missing`).
/// Pour un symbole Python, la résolution 3 étages s'applique.
pub fn resolve_anchor(
    repo_root: &Path,
    anchor_ref: &str,
    anchor_kind: AnchorKind,
    expected_hash: Option<&str>,
) -> AnchorResult {
    let (path_part, symbol) = match anchor_ref.split_once('#') {
        Some((p, s)) => (p, Some(s)),
        None => (anchor_ref, None),
    };

    let root = match repo_root.canonicalize() {
        Ok(r) => r,
        Err(_) => return base_result(anchor_ref, expected_hash),
    };

    // Confinement racine (Review Focus #1) : refus → Missing.
    let anchored = match resolve_confined(&root, path_part) {
        Ok(p) => p,
        Err(()) => return base_result(anchor_ref, expected_hash),
    };

    let is_python = Path::new(path_part).extension().and_then(|s| s.to_str()) == Some("py");
    let use_symbol = match anchor_kind {
        AnchorKind::File => false,
        AnchorKind::Signature | AnchorKind::BodyNormalized => is_python && symbol.is_some(),
    };

    match (use_symbol, symbol) {
        (true, Some(sym)) => resolve_symbol(&root, &anchored, sym, anchor_kind, expected_hash, anchor_ref),
        _ => resolve_file(&anchored, expected_hash, anchor_ref),
    }
}