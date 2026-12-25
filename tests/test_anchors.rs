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