//! Tests de la Tâche 1 — modèle de note + validation de schéma D21.
//!
//! Couvre : parsing d'une note valide, rejet des enums fermés D21
//! (`anchor_kind`, `type`, `anchors` non vide), rejet d'un fichier de note
//! malformé, et chargement d'un dossier de notes valides.

use pbrain_lab::notes::{load_notes, parse_note, validate_note, NoteError, NoteStatus, NoteType};
use std::path::Path;

#[test]
fn valid_decision_note_parses() {
    let n = parse_note(Path::new("tests/fixture_repo/notes/decision-auth.md")).unwrap();
    assert_eq!(n.ntype, NoteType::Decision);
    assert_eq!(n.status, NoteStatus::Active);
    assert!(!n.anchors.is_empty());
}

#[test]
fn rejects_unknown_anchor_kind_body_and_signature() {
    // l'exemple v3 `body_and_signature` n'existe pas dans l'enum D21 → rejet
    let raw = serde_yaml::from_str::<serde_yaml::Value>(include_str!(
        "fixture_yaml/anchor_kind_body_and_signature.yaml"))
        .unwrap();
    let errs = validate_note(&raw);
    assert!(errs.is_err());
    assert!(
        errs.unwrap_err().iter().any(|e| e.contains("anchor_kind")),
        "l'erreur doit mentionner `anchor_kind`"
    );
}

#[test]
fn rejects_unknown_type() {
    // `trap` (enum des kits Meta/GLM) n'est pas dans l'enum D21 (`gotcha` l'est).
    let raw = serde_yaml::from_str::<serde_yaml::Value>(include_str!(
        "fixture_yaml/type_note_invalid.yaml"))
        .unwrap();
    assert!(validate_note(&raw).is_err());
}

#[test]
fn requires_anchors_min_one() {
    let raw = serde_yaml::from_str::<serde_yaml::Value>(include_str!(
        "fixture_yaml/anchors_empty.yaml"))
        .unwrap();
    assert!(validate_note(&raw).is_err());
}

#[test]
fn rejects_note_file_with_invalid_anchor_kind() {
    // Le fichier .md dont l'ancre porte un `anchor_kind` hors enum D21 doit être
    // rejeté par une erreur de schéma (pas une erreur d'E/S ou de parsing YAML).
    let err = parse_note(Path::new(
        "tests/fixture_repo/notes_invalid/invalid-bad-anchor-kind.md",
    ))
    .unwrap_err();
    assert!(
        matches!(err, NoteError::Schema(_)),
        "erreur inattendue (pas un rejet de schéma) : {err:?}"
    );
}

#[test]
fn loads_valid_notes_from_directory() {
    // `notes/` ne contient qu'une note valide ; le dossier `notes_invalid/` est séparé.
    let notes = load_notes(Path::new("tests/fixture_repo/notes")).unwrap();
    assert_eq!(notes.len(), 1);
    assert_eq!(notes[0].id, "decision-auth-atomicity");
}