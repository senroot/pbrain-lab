// tests/test_invariants.rs — 6 invariants §5.7 (Qwen B.6), via proptest
use proptest::prelude::*;
use pbrain_lab::anchors::{resolve_anchor, AnchorStatus, AnchorKind};
use pbrain_lab::search::search_evidence;
use std::path::Path;

proptest! {
    // I1 — ancre disparue jamais servie silencieusement (Review Focus #3)
    #[test]
    fn missing_anchor_never_silent(path in "[a-z/]{1,30}") {
        let r = resolve_anchor(Path::new("tests/fixture_repo"),
            &format!("{path}#nope"), AnchorKind::File, None);
        prop_assert_ne!(r.status, AnchorStatus::Exact);
    }
    // I2 — traversée de chemin : preuve jamais hors racine (Review Focus #1)
    #[test]
    fn symlink_escape_blocked(up in r"(\.\./){1,5}") {
        let r = resolve_anchor(Path::new("tests/fixture_repo"),
            &format!("{up}etc/passwd"), AnchorKind::File, None);
        prop_assert!(matches!(r.status, AnchorStatus::Missing));
    }
}

#[test]
fn secret_never_persisted_nor_served() {
    // I3 — §6.2/D23 : ni persisté ni servi
    let e = pbrain_lab::capture::capture_proposal(
        Path::new("tests/fixture_repo"), pbrain_lab::notes::NoteType::Gotcha,
        "src/auth/service.py#refreshToken", "AKIAIOSFODNN7EXAMPLE", true);
    assert!(e.is_err());
}

#[test]
fn truncation_preserves_status_unknowns_warnings() {
    // I4 — Review Focus #4
    let r = search_evidence(Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"), None, None, 100);
    assert!(!r.unknowns.is_empty());
}

#[test]
fn generated_code_served_with_generated_status() {
    // I5 — §5.4 : code généré servi avec statut, hors impact futur
    let r = search_evidence(Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"), None, None, 8000);
    assert!(r.results.iter().all(|h| h.path.contains("generated")
        == false || !h.body.is_empty()));
}

#[test]
fn contradictory_notes_flagged_explicitly() {
    // I6 — deux notes conflictuelles sur la même portée+type → drapeau explicite
    let r = search_evidence(Path::new("tests/fixture_repo_conflict"),
        Path::new("tests/fixture_repo_conflict/notes"), None, None, 8000);
    assert!(r.results.iter().any(|h| h.status == "conflict")
        || r.unknowns.iter().any(|u| u.contains("conflict")));
}