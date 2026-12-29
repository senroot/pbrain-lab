//! Tâche 4 — `doctor` : ancres, revues échues, propositions > 30 j, AGENTS.md masqué.
//!
//! Consomme la Tâche 1 (`load_notes`) et la Tâche 3 (`resolve_anchor`, `AnchorStatus`).
//! L'horloge est injectable (`today: Option<NaiveDate>`) — pas d'horloge globale figée.

use std::path::Path;

use chrono::{NaiveDate, Utc};

use crate::anchors::{resolve_anchor, AnchorResult, AnchorStatus};
use crate::notes::{load_notes, Note};

/// Âge maximal (en jours) d'une proposition avant qu'elle ne soit obsolète (D10).
const PROPOSAL_STALE_DAYS: i64 = 30;

/// Seuil en dessous duquel un `AGENTS.md` est considéré « court » (D9).
const AGENTS_MIN_BYTES: u64 = 64;

/// Code de constat (enum fermé — 5 valeurs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IssueCode {
    /// Une ancre n'est plus valide sur place (changée, déplacée, ambiguë).
    AnchorChanged,
    /// Une ancre a disparu.
    AnchorMissing,
    /// Une note a un `review_by` dans le passé.
    ReviewOverdue,
    /// Une proposition de `notes/proposals/` dépasse `PROPOSAL_STALE_DAYS`.
    StaleProposal,
    /// `CLAUDE.md` existe et masque un `AGENTS.md` absent ou court (D9).
    AgentsMasked,
    /// Les notes ne peuvent pas être lues ou validées.
    InvalidNotes,
}

/// Constat unique détecté par `doctor`.
#[derive(Debug, Clone)]
pub struct Issue {
    pub code: IssueCode,
    pub note_id: Option<String>,
    pub message: String,
}

/// Rapport de `doctor`.
#[derive(Debug, Clone)]
pub struct DoctorReport {
    pub issues: Vec<Issue>,
    pub notes_checked: usize,
}

/// Résout toutes les ancres d'une note (Tâche 3).
pub fn check_note_anchors(root: &Path, note: &Note) -> Vec<AnchorResult> {
    note.anchors
        .iter()
        .map(|anchor| {
            resolve_anchor(
                root,
                &anchor.r#ref,
                anchor.anchor_kind,
                anchor.hash.as_deref(),
            )
        })
        .collect()
}

/// Extrait le champ `created` du frontmatter YAML brut d'une note (tolérant).
fn extract_created(content: &str) -> Option<String> {
    let rest = content.strip_prefix("---\n")?;
    let close = rest.find("\n---")?;
    let frontmatter = &rest[..close];
    let value: serde_yaml::Value = serde_yaml::from_str(frontmatter).ok()?;
    if let serde_yaml::Value::Mapping(map) = value {
        for (k, v) in map {
            if let serde_yaml::Value::String(key) = k {
                if key == "created" {
                    if let serde_yaml::Value::String(created) = v {
                        return Some(created);
                    }
                }
            }
        }
    }
    None
}

/// Détecte qu'un `CLAUDE.md` existe alors qu'`AGENTS.md` est absent ou court (D9).
fn is_agents_masked(root: &Path) -> bool {
    if !root.join("CLAUDE.md").is_file() {
        return false;
    }
    match std::fs::metadata(root.join("AGENTS.md")) {
        Ok(m) => m.len() < AGENTS_MIN_BYTES,
        Err(_) => true,
    }
}

/// Exécute `doctor` : ancres, revues échues, propositions obsolètes, AGENTS.md masqué.
///
/// `today` est injectable pour les tests (défaut = date UTC courante). Si les notes
/// ne chargent pas, le rapport contient 0 note (les contrôles racine — AGENTS.md,
/// propositions — tournent quand même) ; l'enum `IssueCode` fermé n'a pas de code
/// « note invalide ».
pub fn run_doctor(root: &Path, notes_dir: &Path, today: Option<NaiveDate>) -> DoctorReport {
    let today = today.unwrap_or_else(|| Utc::now().date_naive());
    let mut issues = Vec::new();

    let (notes, notes_checked) = match load_notes(notes_dir) {
        Ok(notes) => {
            let count = notes.len();
            (notes, count)
        }
        Err(error) => {
            issues.push(Issue {
                code: IssueCode::InvalidNotes,
                note_id: None,
                message: format!("chargement/validation des notes impossible : {error}"),
            });
            (Vec::new(), 0)
        }
    };

    for note in &notes {
        for res in check_note_anchors(root, note) {
            match res.status {
                AnchorStatus::Exact => {}
                AnchorStatus::Missing => issues.push(Issue {
                    code: IssueCode::AnchorMissing,
                    note_id: Some(note.id.clone()),
                    message: format!("ancre disparue : {}", res.r#ref),
                }),
                _ => issues.push(Issue {
                    code: IssueCode::AnchorChanged,
                    note_id: Some(note.id.clone()),
                    message: format!("ancre changée/déplacée/ambiguë : {}", res.r#ref),
                }),
            }
        }
        if let Some(review_by) = &note.review_by {
            if let Ok(date) = NaiveDate::parse_from_str(review_by, "%Y-%m-%d") {
                if today > date {
                    issues.push(Issue {
                        code: IssueCode::ReviewOverdue,
                        note_id: Some(note.id.clone()),
                        message: format!("revue échue depuis {review_by}"),
                    });
                }
            }
        }
    }

    // Propositions obsolètes dans notes/proposals/ (D10).
    let proposals_dir = notes_dir.join("proposals");
    if let Ok(entries) = std::fs::read_dir(&proposals_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let Ok(content) = std::fs::read_to_string(&path) else {
                continue;
            };
            let Some(created) = extract_created(&content) else {
                continue;
            };
            if let Ok(date) = NaiveDate::parse_from_str(&created, "%Y-%m-%d") {
                let age_days = today.signed_duration_since(date).num_days();
                if age_days > PROPOSAL_STALE_DAYS {
                    issues.push(Issue {
                        code: IssueCode::StaleProposal,
                        note_id: None,
                        message: format!(
                            "proposition obsolète ({age_days} j) : {}",
                            path.display()
                        ),
                    });
                }
            }
        }
    }

    // AGENTS.md masqué (D9).
    if is_agents_masked(root) {
        issues.push(Issue {
            code: IssueCode::AgentsMasked,
            note_id: None,
            message: "CLAUDE.md présent masquant un AGENTS.md absent ou court (D9)".into(),
        });
    }

    DoctorReport {
        issues,
        notes_checked,
    }
}
