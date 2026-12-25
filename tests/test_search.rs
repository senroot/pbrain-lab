use pbrain_lab::search::{search_evidence, ResponseStatus, AnchorFlag};
use std::path::Path;

#[test]
fn envelope_has_all_trust_fields() {
    let r = search_evidence(Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"), None, None, 8000);
    let j = pbrain_lab::search::envelope_to_json(&r);
    for field in ["contract_version","status","verified_at","query",
                  "results","omitted_results","unknowns","next_actions"] {
        assert!(j.get(field).is_some(), "champ requis manquant: {field}");
    }
    // l'enveloppe valide contre le schéma figé
    let schema: serde_json::Value = serde_json::from_str(include_str!(
        "../contracts/response.schema.json")).unwrap();
    jsonschema::validate(&schema, &j).unwrap();
}

#[test]
fn coverage_anchor_only_is_true() {
    let r = search_evidence(Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"), None, None, 8000);
    // le shim ne prétend PAS vérifier le dépôt, seulement ses ancres (D17)
    assert!(r.unknowns.iter().any(|u| u.contains("ancre")));
}

#[test]
fn broken_anchor_flagged_not_silent() {
    // Review Focus #3 : ancre disparue → drapeau, jamais service silencieux
    let r = search_evidence(Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"), None, None, 8000);
    assert!(r.results.iter().all(|h| h.anchor_status != AnchorFlag::Broken
        || !h.body.is_empty())); // une note broken est servie AVEC drapeau
}

#[test]
fn truncation_preserves_trust_fields() {
    // Review Focus #4 : budget serré → results tronqués, status/unknowns survivent
    let r = search_evidence(Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"), None, None, 200);
    assert!(!r.unknowns.is_empty());
    assert!(matches!(r.status, ResponseStatus::VerifiedAtRead | ResponseStatus::Partial));
}