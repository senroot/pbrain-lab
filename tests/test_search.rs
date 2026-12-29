use pbrain_lab::search::{search_evidence, AnchorFlag, ResponseStatus};
use std::path::Path;

#[test]
fn envelope_has_all_trust_fields() {
    let r = search_evidence(
        Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"),
        None,
        None,
        8000,
    );
    let j = pbrain_lab::search::envelope_to_json(&r);
    for field in [
        "contract_version",
        "status",
        "verified_at",
        "query",
        "results",
        "omitted_results",
        "unknowns",
        "next_actions",
    ] {
        assert!(j.get(field).is_some(), "champ requis manquant: {field}");
    }
    // l'enveloppe valide contre le schéma figé
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../contracts/response.schema.json")).unwrap();
    jsonschema::validate(&schema, &j).unwrap();
}

#[test]
fn coverage_anchor_only_is_true() {
    let r = search_evidence(
        Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"),
        None,
        None,
        8000,
    );
    // le shim ne prétend PAS vérifier le dépôt, seulement ses ancres (D17)
    assert!(r.unknowns.iter().any(|u| u.contains("ancre")));
}

#[test]
fn broken_anchor_flagged_not_silent() {
    // Review Focus #3 : ancre disparue → drapeau, jamais service silencieux
    let r = search_evidence(
        Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"),
        None,
        None,
        8000,
    );
    assert!(r
        .results
        .iter()
        .all(|h| h.anchor_status != AnchorFlag::Broken || !h.body.is_empty())); // une note broken est servie AVEC drapeau
}

#[test]
fn truncation_preserves_trust_fields() {
    // Review Focus #4 : budget serré → results tronqués, status/unknowns survivent
    let r = search_evidence(
        Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"),
        None,
        None,
        200,
    );
    assert!(!r.unknowns.is_empty());
    assert!(matches!(
        r.status,
        ResponseStatus::VerifiedAtRead | ResponseStatus::Partial
    ));
}

#[test]
fn degraded_anchor_never_claims_verified_at_read() {
    let r = search_evidence(
        Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"),
        None,
        None,
        8000,
    );
    assert_eq!(r.status, ResponseStatus::Partial);
    assert!(r
        .unknowns
        .iter()
        .any(|item| item.contains("ancre dégradée")));
}

#[test]
fn archived_notes_are_hidden_and_needs_review_is_marked_partial() {
    let root = std::env::temp_dir().join(format!(
        "pbrain-search-status-{}",
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let notes = root.join("notes");
    let source = root.join("src");
    std::fs::create_dir_all(&notes).unwrap();
    std::fs::create_dir_all(&source).unwrap();
    std::fs::write(source.join("lib.rs"), "pub fn retained() {}\n").unwrap();
    let note = |id: &str, status: &str| {
        format!(
            "---\nid: {id}\ntype: decision\nstatus: {status}\ncreated: '2026-12-29'\nscope:\n  paths:\n    - src\nanchors:\n  - anchor_kind: file\n    ref: src/lib.rs\n    on_change: inform\n---\n\n# {id}\n"
        )
    };
    std::fs::write(notes.join("archived.md"), note("archived", "archived")).unwrap();
    std::fs::write(notes.join("review.md"), note("review", "needs_review")).unwrap();

    let response = search_evidence(&root, &notes, None, None, 8000);
    assert_eq!(response.status, ResponseStatus::Partial);
    assert_eq!(response.results.len(), 1);
    assert_eq!(response.results[0].id, "review");
    let _ = std::fs::remove_dir_all(root);
}
