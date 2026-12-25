//! Tâche 2 — Normaliseurs `norm-v0` + hash BLAKE3.
//!
//! Spec gelée : `contracts/anchors-norm-v0.md` (norm-v0, gel D21).
//! - `content_hash` : `blake3:<64 hex>` (motif `^blake3:[0-9a-f]{64}$`, divergence #7).
//! - `normalize_file` : BLAKE3 des octets bruts (`raw/norm-v0`), aucune normalisation.
//! - `normalize_signature` / `normalize_body` : tree-sitter (divergence #8), Python
//!   uniquement en incrément 0 ; autres langages → `None` (repli ancre `file` jusqu'à D4).
//! - `norm-v0` conserve les docstrings (choix conservateur Qwen B.2.3).

use unicode_normalization::UnicodeNormalization;

/// Version du crate `tree-sitter-python` (grammaire Python de norm-v0).
/// Doit rester synchrone avec la version déclarée dans `Cargo.toml`.
/// Privé : l'interface publique est `normalizer_id` (constat minor, revue Tâche 2).
const TREE_SITTER_PYTHON_VERSION: &str = "0.25.0";

/// Identifiant du normaliseur fichier (`raw/norm-v0`).
pub const NORMALIZER_FILE: &str = "raw/norm-v0";

/// Hash BLAKE3 d'un texte, au format `blake3:<64 hex>` (divergence #7).
pub fn content_hash(text: &str) -> String {
    format!("blake3:{}", blake3::hash(text.as_bytes()).to_hex())
}

/// Normaliseur fichier : BLAKE3 des octets bruts, sans normalisation (`raw/norm-v0`).
pub fn normalize_file(bytes: &[u8]) -> String {
    format!("blake3:{}", blake3::hash(bytes).to_hex())
}

/// Identifiant du normaliseur pour un langage : `ts-<lang>@<ver>/norm-v0`.
///
/// En incrément 0 seul `python` est supporté (grammaire tree-sitter versionnée).
/// Pour les autres langages, l'identifiant est émis avec la version `0` (non
/// résolue) : en pratique l'incrément 0 ne produit pas d'ancre signature/body
/// pour ces langages — repli ancre `file` jusqu'à D4 (divergence #8).
pub fn normalizer_id(lang: &str) -> String {
    match lang {
        "python" => format!("ts-python@{TREE_SITTER_PYTHON_VERSION}/norm-v0"),
        other => format!("ts-{other}@0/norm-v0"),
    }
}

/// Normalisation texte norm-v0 : NFC → runs d'espaces réduits à un espace → strip.
fn normalize_text(text: &str) -> String {
    let nfc: String = text.nfc().collect();
    let mut out = String::with_capacity(nfc.len());
    let mut in_ws = false;
    for ch in nfc.chars() {
        if ch.is_whitespace() {
            if !in_ws {
                out.push(' ');
                in_ws = true;
            }
        } else {
            out.push(ch);
            in_ws = false;
        }
    }
    out.trim().to_string()
}

/// Parse `src` avec la grammaire Python ; `None` si le parseur échoue.
fn parse_python(src: &str) -> Option<tree_sitter::Tree> {
    let mut parser = tree_sitter::Parser::new();
    parser
        .set_language(&tree_sitter_python::LANGUAGE.into())
        .ok()?;
    parser.parse(src, None)
}

/// Première définition de niveau racine (fonction, classe, ou définition décorée).
///
/// Pour `decorated_definition`, la définition interne est retenue : les décorateurs
/// sont exclus de la signature (métadonnées, pas identité du symbole).
fn find_definition<'tree>(root: &tree_sitter::Node<'tree>) -> Option<tree_sitter::Node<'tree>> {
    let mut cursor = root.walk();
    for child in root.named_children(&mut cursor) {
        match child.kind() {
            "function_definition" | "class_definition" => return Some(child),
            "decorated_definition" => {
                if let Some(inner) = child.child_by_field_name("definition") {
                    return Some(inner);
                }
            }
            _ => {}
        }
    }
    None
}

/// Fin du span de signature (nœud privé du corps, annotation de retour incluse).
fn signature_end(def: &tree_sitter::Node) -> Option<usize> {
    match def.kind() {
        "function_definition" => {
            if let Some(rt) = def.child_by_field_name("return_type") {
                return Some(rt.end_byte());
            }
            def.child_by_field_name("parameters").map(|p| p.end_byte())
        }
        "class_definition" => {
            if let Some(sc) = def.child_by_field_name("superclasses") {
                return Some(sc.end_byte());
            }
            def.child_by_field_name("name").map(|n| n.end_byte())
        }
        _ => None,
    }
}

/// Collecte récursive des ranges de commentaires (nœud `comment`) sous `node`.
fn collect_comments(node: &tree_sitter::Node, out: &mut Vec<(usize, usize)>) {
    if node.kind() == "comment" {
        out.push((node.start_byte(), node.end_byte()));
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        collect_comments(&child, out);
    }
}

/// Retire les commentaires d'un span : chaque commentaire est remplacé par un
/// espace (les mots voisins ne se collent pas).
fn remove_comments(
    src: &str,
    range: std::ops::Range<usize>,
    comments: &[(usize, usize)],
) -> String {
    let mut sorted = comments.to_vec();
    sorted.sort();
    let mut out = String::with_capacity(range.len());
    let mut pos = range.start;
    for &(c_start, c_end) in &sorted {
        if c_start >= range.end {
            break;
        }
        let from = c_start.max(range.start);
        let to = c_end.min(range.end);
        if to <= pos {
            continue;
        }
        out.push_str(&src[pos..from]);
        out.push(' ');
        pos = to;
    }
    out.push_str(&src[pos..range.end]);
    out
}

/// Hash de la signature d'un symbole Python (norm-v0).
///
/// `src` doit contenir la définition du symbole (extrait par le consommateur,
/// ex. Tâche 3 via tree-sitter) : la première définition de niveau racine est
/// normalisée. Span de signature = début du nœud → fin de l'annotation de
/// retour (si présente) ou des paramètres ; décorateurs exclus. Puis NFC →
/// runs d'espaces réduits → strip → BLAKE3. `None` si `lang != "python"` ou
/// si aucune définition n'est trouvée.
pub fn normalize_signature(src: &str, lang: &str) -> Option<String> {
    if lang != "python" {
        return None;
    }
    let tree = parse_python(src)?;
    let root = tree.root_node();
    let def = find_definition(&root)?;
    let end = signature_end(&def)?;
    let sig = &src[def.start_byte()..end];
    Some(content_hash(&normalize_text(sig)))
}

/// Hash du corps normalisé d'un symbole Python (norm-v0).
///
/// Nœud complet de la définition → commentaires retirés (remplacés par un
/// espace) → NFC → runs d'espaces réduits → strip → BLAKE3. Les docstrings
/// sont CONSERVÉES (norm-v0 est conservateur, Qwen B.2.3). `None` si
/// `lang != "python"` ou si aucune définition n'est trouvée.
pub fn normalize_body(src: &str, lang: &str) -> Option<String> {
    if lang != "python" {
        return None;
    }
    let tree = parse_python(src)?;
    let root = tree.root_node();
    let def = find_definition(&root)?;
    let mut comments = Vec::new();
    collect_comments(&def, &mut comments);
    let body = remove_comments(src, def.start_byte()..def.end_byte(), &comments);
    Some(content_hash(&normalize_text(&body)))
}