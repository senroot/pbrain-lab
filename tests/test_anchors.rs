// tests/test_anchors.rs (partie 1 — Tâche 2 : hash + normaliseur fichier)
use pbrain_lab::norm::{content_hash, normalize_file, NORMALIZER_FILE};

#[test]
fn content_hash_matches_blake3_pattern() {
    let h = content_hash("x");
    assert!(h.starts_with("blake3:"));
    assert_eq!(h.len(), "blake3:".len() + 64);
    assert!(h[7..].chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn normalize_file_stable_and_distinguishing() {
    let a = normalize_file(b"fn f() {}");
    let b = normalize_file(b"fn f() {}");
    let c = normalize_file(b"fn g() {}");
    assert_eq!(a, b);
    assert_ne!(a, c);
}

#[test]
fn file_normalizer_id_is_raw_norm_v0() {
    assert_eq!(NORMALIZER_FILE, "raw/norm-v0");
}

// tests/test_anchors.rs (partie 2 — Tâche 3 : résolution d'ancre)
use pbrain_lab::anchors::{resolve_anchor, AnchorStatus, AnchorKind};
use std::path::Path;

#[test]
fn exact_when_hash_matches() {
    let r = resolve_anchor(Path::new("tests/fixture_repo"),
        "src/auth/service.py#refreshToken", AnchorKind::BodyNormalized, None);
    assert_eq!(r.status, AnchorStatus::Exact);
    assert!(r.serves_ok());
}

#[test]
fn changed_when_body_differs_same_symbol() {
    // fixture: refreshToken modifié sous l'ancre
    let r = resolve_anchor(Path::new("tests/fixture_repo"),
        "src/auth/service.py#refreshToken", AnchorKind::BodyNormalized,
        Some("blake3:0000000000000000000000000000000000000000000000000000000000000000"));
    assert_eq!(r.status, AnchorStatus::Changed);
    assert!(!r.serves_ok());
}

#[test]
fn ambiguous_move_yields_ambiguous() {
    // Review Focus #5 : deux candidats non ambigus → jamais de choix auto
    let r = resolve_anchor(Path::new("tests/fixture_repo"),
        "src/auth/old.py#refreshToken", AnchorKind::Signature, None);
    assert_eq!(r.status, AnchorStatus::Ambiguous);
}

#[test]
fn generated_dir_excluded_from_move_targets() {
    // un symbole dans generated/ ne doit jamais être cible de moved
    let r = resolve_anchor(Path::new("tests/fixture_repo"),
        "src/auth/service.py#GenClient", AnchorKind::Signature, None);
    assert_ne!(r.status, AnchorStatus::Moved);
}