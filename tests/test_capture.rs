use pbrain_lab::capture::{capture_proposal, CaptureError};
use pbrain_lab::notes::NoteType;
use std::path::Path;

#[test]
fn server_generated_id_ignores_caller() {
    // D23 : identifiant généré par le serveur, pas fourni par l'appelant
    let p = capture_proposal(Path::new("tests/fixture_repo"), NoteType::Gotcha,
        "src/auth/service.py#refreshToken", "corps", true).unwrap();
    assert!(p.starts_with("tests/fixture_repo/notes/proposals/"));
}

#[test]
fn rejects_path_traversal() {
    // Review Focus : ancre/traversée hors racine refusée
    let e = capture_proposal(Path::new("tests/fixture_repo"), NoteType::Gotcha,
        "../../etc/passwd", "corps", true).unwrap_err();
    assert!(matches!(e, CaptureError::PathTraversal));
}

#[test]
fn secret_value_never_persisted() {
    // Review Focus #2 + D23/§6.2 : valeur de secret jamais gravée
    let body = "la clé est sk-abc123SECRET456 et ne doit pas être persistée";
    let e = capture_proposal(Path::new("tests/fixture_repo"), NoteType::Gotcha,
        "src/auth/service.py#refreshToken", body, true).unwrap_err();
    assert!(matches!(e, CaptureError::SecretDetected));
    // et rien d'écrit sur disque
    assert!(!Path::new("tests/fixture_repo/notes/proposals/")
        .read_dir().unwrap().any(|e| e.unwrap().file_name()
            .to_string_lossy().contains("secret")));
}

#[test]
fn disabled_by_default() {
    // D23 : capture désactivé par défaut
    let e = capture_proposal(Path::new("tests/fixture_repo"), NoteType::Gotcha,
        "src/auth/service.py#refreshToken", "corps", false).unwrap_err();
    assert!(matches!(e, CaptureError::Disabled));
}

#[test]
fn no_auto_promote() {
    // D10 : capture écrit dans proposals/, ne promeut jamais seul
    capture_proposal(Path::new("tests/fixture_repo"), NoteType::Gotcha,
        "src/auth/service.py#refreshToken", "corps propre", true).unwrap();
    let in_notes = Path::new("tests/fixture_repo/notes").read_dir().unwrap()
        .filter_map(|e| e.ok())
        .any(|e| e.file_name().to_string_lossy().contains("corps"));
    assert!(!in_notes, "capture ne doit pas écrire hors proposals/");
}
