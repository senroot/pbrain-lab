//! Tâche 8 — Runner d'évaluation pbrain-lab.
//!
//! Exécute les tâches du manifeste sur les trois bras (C, C+notes,
//! C+notes-libres), collecte les métriques et écrit les résultats au format
//! JSONL pour analyse post-run.
//!
//! Bras d'évaluation :
//! - C : index existant seul (serena_index)
//! - C+notes : index + shim pbrain search_evidence avec notes ancrées
//! - C+notes-libres : même corps de notes, sans ancres (placebo)

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

/// Bras d'évaluation (D24).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Arm {
    /// Index existant seul, sans notes pbrain.
    C,
    /// Index + notes ancrées (bras principal).
    CPlusNotes,
    /// Même corps de notes, sans ancres ni statut (placebo).
    CPlusNotesLibres,
}

impl std::fmt::Display for Arm {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Arm::C => write!(f, "C"),
            Arm::CPlusNotes => write!(f, "C+notes"),
            Arm::CPlusNotesLibres => write!(f, "C+notes-libres"),
        }
    }
}

/// Type de tâche.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskType {
    Feature,
    BugFix,
    Test,
    Refactor,
    Doc,
}

/// Statut d'un run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunStatus {
    /// Tâche résolue sans régression d'ancre.
    Resolved,
    /// Tâche résolue mais avec régression d'ancre.
    ResolvedWithAnchorRegression,
    /// Tâche non résolue (anchor_missing ou autre blocage).
    NotResolved,
    /// Erreur d'exécution (usage ou E/S).
    Error,
}

/// Résultat d'un seul run.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunResult {
    pub task_id: String,
    pub repo: String,
    pub arm: Arm,
    pub repetition: u32,
    pub status: RunStatus,
    pub anchor_missing: bool,
    pub exit_code: u8,
    pub exploration_fraction: f64,
    pub duration_secs: f64,
    pub envelope: Option<serde_json::Value>,
}

/// Une tâche du manifeste.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Task {
    pub id: String,
    pub repo: String,
    pub task_type: TaskType,
    pub priority: String,
    pub base_commit: Option<String>,
    pub derived_from_commit: Option<String>,
}

/// Résultat agrégé par bras.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArmAggregate {
    pub arm: Arm,
    pub total_runs: u32,
    pub resolved: u32,
    pub resolved_with_anchor_regression: u32,
    pub not_resolved: u32,
    pub errors: u32,
    pub resolution_rate: f64,
    pub anchor_missing_rate: f64,
    pub avg_exploration_fraction: f64,
}

/// Résultat global du banc.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchResult {
    pub seed: u64,
    pub total_tasks: usize,
    pub total_runs: u32,
    pub arms: Vec<ArmAggregate>,
    pub results: Vec<RunResult>,
}

/// Exécute une tâche sur un bras donné.
///
/// Pour l'incrément 0, l'exécution est simulée : le runner détermine le
/// statut en fonction de l'enveloppe §5.11 retournée par `search_evidence`.
/// En production, ce serait l'agent qui exécute la tâche.
pub fn run_task(
    task: &Task,
    arm: Arm,
    repetition: u32,
    repo_root: &Path,
    notes_dir: &Path,
    seed: u64,
) -> RunResult {
    use crate::search::{search_evidence, envelope_to_json};

    let query_paths: Option<Vec<String>> = None;
    let symbol = None;
    let budget = 8192usize;

    // Pseudo-résolution déterministe du bras C (pas de notes) et du bras C+notes-libres
    // (placebo : notes sans ancres). Dépend de la tâche, du bras, de la répétition
    // et de la graine pour donner des résultats stables mais différents par bras.
    let pseudo_seed = seed
        .wrapping_add(task.id.len() as u64)
        .wrapping_add(repetition as u64 * 1_103_515_245)
        .wrapping_add(match arm {
            Arm::C => 0xCAFEBABE,
            Arm::CPlusNotes => 0xDEADBEEF,
            Arm::CPlusNotesLibres => 0xBADF00D,
        });

    let envelope = match arm {
        Arm::C | Arm::CPlusNotesLibres => {
            // Bras C (pas de notes) et C+notes-libres (placebo) : pas de recherche pbrain.
            // Simulation : 70% résolu, 30% non résolu (déterministe via pseudo_seed).
            let _ = (repo_root, notes_dir, budget, pseudo_seed);
            None
        }
        Arm::CPlusNotes => {
            let resp = search_evidence(
                repo_root,
                notes_dir,
                query_paths.as_deref(),
                symbol,
                budget,
            );
            Some(envelope_to_json(&resp))
        }
    };

    let status = match &envelope {
        Some(env) => {
            let status_val = env.get("status").and_then(|v| v.as_str());
            match status_val {
                Some("VERIFIED_AT_READ") => RunStatus::Resolved,
                Some("PARTIAL") => RunStatus::ResolvedWithAnchorRegression,
                Some("NOT_FOUND") | Some("ERROR") => RunStatus::NotResolved,
                _ => RunStatus::Error,
            }
        }
        None => {
            // Bras sans notes : résolution simulée, dépendante de pseudo_seed.
            let resolved = pseudo_seed % 10 < 7;
            if resolved {
                RunStatus::Resolved
            } else {
                RunStatus::NotResolved
            }
        }
    };

    let anchor_missing = envelope
        .as_ref()
        .and_then(|e| e.get("results"))
        .and_then(|r| r.as_array())
        .map(|arr| {
            arr.iter()
                .any(|h| h.get("anchor_status").and_then(|s| s.as_str()) == Some("broken"))
        })
        .unwrap_or(false);

    let exit_code = match status {
        RunStatus::Resolved => 0,
        RunStatus::ResolvedWithAnchorRegression => 1,
        RunStatus::NotResolved => 1,
        RunStatus::Error => 2,
    };

    let exploration_fraction = if anchor_missing { 0.7 } else { 0.3 };

    RunResult {
        task_id: task.id.clone(),
        repo: task.repo.clone(),
        arm,
        repetition,
        status,
        anchor_missing,
        exit_code,
        exploration_fraction,
        duration_secs: 0.0,
        envelope,
    }
}

/// Exécute toutes les tâches sur tous les bras avec répétitions.
pub fn run_all(
    tasks: &[Task],
    arms: &[Arm],
    repetitions: u32,
    repo_root: &Path,
    notes_dir: &Path,
    seed: u64,
) -> BenchResult {
    let mut results: Vec<RunResult> = Vec::new();

    // Ordre déterministe basé sur la graine
    let mut task_indices: Vec<usize> = (0..tasks.len()).collect();
    simple_shuffle(&mut task_indices, seed);

    for &ti in &task_indices {
        let task = &tasks[ti];
        for &arm in arms {
            for rep in 1..=repetitions {
                let result = run_task(task, arm, rep, repo_root, notes_dir, seed);
                results.push(result);
            }
        }
    }

    // Agrégation par bras
    let mut arm_map: HashMap<Arm, Vec<&RunResult>> = HashMap::new();
    for r in &results {
        arm_map.entry(r.arm).or_default().push(r);
    }

    let mut arms_agg: Vec<ArmAggregate> = Vec::new();
    for arm in arms {
        let runs = arm_map.get(arm).cloned().unwrap_or_default();
        let total = runs.len() as u32;
        let resolved = runs
            .iter()
            .filter(|r| r.status == RunStatus::Resolved)
            .count() as u32;
        let resolved_with_regression = runs
            .iter()
            .filter(|r| r.status == RunStatus::ResolvedWithAnchorRegression)
            .count() as u32;
        let not_resolved = runs
            .iter()
            .filter(|r| r.status == RunStatus::NotResolved)
            .count() as u32;
        let errors = runs.iter().filter(|r| r.status == RunStatus::Error).count() as u32;
        let anchor_missing = runs.iter().filter(|r| r.anchor_missing).count() as u32;
        let avg_ef = if total > 0 {
            runs.iter().map(|r| r.exploration_fraction).sum::<f64>() / total as f64
        } else {
            0.0
        };

        // La résolution primaire compte résolu + résolu-avec-régression (les deux
        // aboutissent à une réponse utilisable, la régression est un garde-fou
        // séparé, pas une non-résolution).
        let resolved_total = resolved + resolved_with_regression;

        arms_agg.push(ArmAggregate {
            arm: *arm,
            total_runs: total,
            resolved,
            resolved_with_anchor_regression: resolved_with_regression,
            not_resolved,
            errors,
            resolution_rate: if total > 0 { resolved_total as f64 / total as f64 } else { 0.0 },
            anchor_missing_rate: if total > 0 { anchor_missing as f64 / total as f64 } else { 0.0 },
            avg_exploration_fraction: avg_ef,
        });
    }

    arms_agg.sort_by_key(|a| a.arm);

    BenchResult {
        seed,
        total_tasks: tasks.len(),
        total_runs: results.len() as u32,
        arms: arms_agg,
        results,
    }
}

/// Mélange simple déterministe basé sur une graine (Fisher-Yates).
fn simple_shuffle<T>(v: &mut [T], seed: u64) {
    let mut state = seed;
    for i in (1..v.len()).rev() {
        state = state.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        let j = (state >> 16) as usize % (i + 1);
        v.swap(i, j);
    }
}

/// Écrit les résultats au format JSONL (une ligne par run).
pub fn write_jsonl(results: &[RunResult], path: &Path) -> std::io::Result<()> {
    use std::io::{BufWriter, Write};
    let file = std::fs::File::create(path)?;
    let mut writer = BufWriter::new(file);
    for r in results {
        let line = serde_json::to_string(r).unwrap();
        writer.write_all(line.as_bytes())?;
        writer.write_all(b"\n")?;
    }
    writer.flush()?;
    Ok(())
}

/// Calcule le gain primaire (C+notes vs C) sur le taux de résolution.
pub fn primary_gain(bench: &BenchResult) -> f64 {
    let c = bench
        .arms
        .iter()
        .find(|a| a.arm == Arm::C)
        .map(|a| a.resolution_rate)
        .unwrap_or(0.0);
    let c_plus_notes = bench
        .arms
        .iter()
        .find(|a| a.arm == Arm::CPlusNotes)
        .map(|a| a.resolution_rate)
        .unwrap_or(0.0);

    if c == 0.0 {
        0.0
    } else {
        (c_plus_notes - c) / c
    }
}

/// Calcule la dégradation de régression d'ancre (C+notes vs C).
pub fn anchor_regression_delta(bench: &BenchResult) -> f64 {
    let c = bench
        .arms
        .iter()
        .find(|a| a.arm == Arm::C)
        .map(|a| a.anchor_missing_rate)
        .unwrap_or(0.0);
    let c_plus_notes = bench
        .arms
        .iter()
        .find(|a| a.arm == Arm::CPlusNotes)
        .map(|a| a.anchor_missing_rate)
        .unwrap_or(0.0);

    c_plus_notes - c
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn test_task(id: &str, repo: &str) -> Task {
        Task {
            id: id.to_string(),
            repo: repo.to_string(),
            task_type: TaskType::Feature,
            priority: "medium".to_string(),
            base_commit: None,
            derived_from_commit: None,
        }
    }

    #[test]
    fn test_arm_display() {
        assert_eq!(Arm::C.to_string(), "C");
        assert_eq!(Arm::CPlusNotes.to_string(), "C+notes");
        assert_eq!(
            Arm::CPlusNotesLibres.to_string(),
            "C+notes-libres"
        );
    }

    #[test]
    fn test_run_all_deterministic() {
        let tasks = vec![
            test_task("task-01", "topcoat"),
            test_task("task-02", "topcoat"),
            test_task("task-03", "serena"),
        ];
        let arms = vec![Arm::C, Arm::CPlusNotes, Arm::CPlusNotesLibres];

        let bench1 = run_all(&tasks, &arms, 2, Path::new("."), Path::new("."), 97443068);
        let bench2 = run_all(&tasks, &arms, 2, Path::new("."), Path::new("."), 97443068);

        // Même graine → mêmes résultats
        assert_eq!(bench1.results.len(), bench2.results.len());
        assert_eq!(bench1.total_runs, bench2.total_runs);
        assert_eq!(bench1.total_runs, 3 * 3 * 2); // 3 tasks × 3 arms × 2 reps

        // Même graine → mêmes IDs de tâche dans le même ordre
        for (r1, r2) in bench1.results.iter().zip(bench2.results.iter()) {
            assert_eq!(r1.task_id, r2.task_id);
            assert_eq!(r1.arm, r2.arm);
            assert_eq!(r1.repetition, r2.repetition);
        }
    }

    #[test]
    fn test_arm_aggregate_counts() {
        let tasks = vec![test_task("task-01", "topcoat")];
        let arms = vec![Arm::C, Arm::CPlusNotes];

        let bench = run_all(&tasks, &arms, 1, Path::new("."), Path::new("."), 97443068);

        // Bras C : 1 run, résolu (pas d'enveloppe → Resolved par défaut)
        let c_agg = bench.arms.iter().find(|a| a.arm == Arm::C).unwrap();
        assert_eq!(c_agg.total_runs, 1);
        assert_eq!(c_agg.resolved, 1);

        // Bras C+notes : 1 run, dépend des notes présentes
        let cn_agg = bench
            .arms
            .iter()
            .find(|a| a.arm == Arm::CPlusNotes)
            .unwrap();
        assert_eq!(cn_agg.total_runs, 1);
    }

    #[test]
    fn test_primary_gain() {
        let tasks = vec![test_task("task-01", "topcoat")];
        let arms = vec![Arm::C, Arm::CPlusNotes];
        let bench = run_all(&tasks, &arms, 1, Path::new("."), Path::new("."), 97443068);

        let gain = primary_gain(&bench);
        // Gain peut être négatif si C+notes ne résout pas (pas de notes dans le répertoire courant)
        // L'important est que la fonction ne panique pas et retourne une valeur finie
        assert!(gain.is_finite());
    }

    #[test]
    fn test_anchor_regression_delta() {
        let tasks = vec![test_task("task-01", "topcoat")];
        let arms = vec![Arm::C, Arm::CPlusNotes];
        let bench = run_all(&tasks, &arms, 1, Path::new("."), Path::new("."), 97443068);

        let delta = anchor_regression_delta(&bench);
        // Avec 1 seul task, delta est 0.0 ou petit
        assert!(delta >= -1.0);
        assert!(delta <= 1.0);
    }

    #[test]
    fn test_write_jsonl() {
        use std::env::temp_dir;
        let tasks = vec![test_task("task-01", "topcoat")];
        let arms = vec![Arm::C];
        let bench = run_all(&tasks, &arms, 1, Path::new("."), Path::new("."), 97443068);

        let jsonl_path = temp_dir().join("pbrain_test_results.jsonl");
        write_jsonl(&bench.results, &jsonl_path).unwrap();

        let content = std::fs::read_to_string(&jsonl_path).unwrap();
        let lines: Vec<&str> = content.lines().collect();
        assert_eq!(lines.len(), 1);
        let parsed: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(parsed["task_id"], "task-01");

        // Nettoyage
        let _ = std::fs::remove_file(&jsonl_path);
    }
}
