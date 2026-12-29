// tests/test_doctor.rs
use pbrain_lab::doctor::{run_doctor, IssueCode};
use std::path::Path;

#[test]
fn detects_anchor_changed() {
    let r = run_doctor(
        Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"),
        None,
    );
    assert!(r.issues.iter().any(|i| i.code == IssueCode::AnchorChanged));
}

#[test]
fn detects_stale_proposal_after_30_days() {
    // fixture: proposal datée de J-45 dans notes/proposals/
    let r = run_doctor(
        Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"),
        None,
    );
    assert!(r.issues.iter().any(|i| i.code == IssueCode::StaleProposal));
}

#[test]
fn detects_masked_agents_md() {
    // fixture: CLAUDE.md présent qui masque AGENTS.md (doctor le signale, D9)
    let r = run_doctor(
        Path::new("tests/fixture_repo_masked"),
        Path::new("tests/fixture_repo_masked/notes"),
        None,
    );
    assert!(r.issues.iter().any(|i| i.code == IssueCode::AgentsMasked));
}

#[test]
fn detects_review_overdue() {
    // fixture: note active avec review_by dans le passé
    let r = run_doctor(
        Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes"),
        None,
    );
    assert!(r.issues.iter().any(|i| i.code == IssueCode::ReviewOverdue));
}

#[test]
fn invalid_notes_are_reported_instead_of_looking_healthy() {
    let r = run_doctor(
        Path::new("tests/fixture_repo"),
        Path::new("tests/fixture_repo/notes_invalid"),
        None,
    );
    assert_eq!(r.notes_checked, 0);
    assert!(r.issues.iter().any(|i| i.code == IssueCode::InvalidNotes));
}
