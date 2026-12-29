//! pbrain — CLI binaire (Tâche 8, plan `2026-12-25-pbrain-lab-core-rust.md`).
//!
//! Enveloppe de réponse §5.11 pour `search` ; codes de sortie homogènes :
//! `0` = OK, `1` = findings bloquants (doctor / notes invalides),
//! `2` = erreur d'usage ou système. `--json` partout pour la consommation machine.
//!
//! Le binaire ne fait **que** de l'adaptation : il délègue toute la logique aux
//! modules de la lib (`pbrain_lab::*`), qui restent la source de vérité testée.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Parser, Subcommand};
use pbrain_lab::capture::{capture_proposal, promote_proposal};
use pbrain_lab::doctor::{run_doctor, IssueCode};
use pbrain_lab::mcp_stdio;
use pbrain_lab::memory::{
    approve_proposal, initialize_memory, load_memory, propose_memory, read_proposal,
    reject_proposal, render_recall, ProjectMemory,
};
use pbrain_lab::notes::NoteType;
use pbrain_lab::parse_note;
use pbrain_lab::search::{envelope_to_json, search_evidence};
use pbrain_lab::runner::{run_all, Arm, Task, TaskType, write_jsonl};
use pbrain_lab::shim::build_mcp_server_with_roots;
use serde_json::json;

#[derive(Parser)]
#[command(
    name = "pbrain",
    version,
    about = "pbrain — mémoire de projet et savoir ancré"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Valide ou recherche des notes ancrées.
    Notes {
        #[command(subcommand)]
        action: NotesAction,
    },
    /// Diagnostic du dépôt : ancres, revues, proposals périmées, agents masqués.
    Doctor(DoctorArgs),
    /// Capture une proposition (gate `capture.enabled` de project.toml, D23).
    Capture(CaptureArgs),
    /// Promouvoir une proposal en note active.
    Promote(PromoteArgs),
    /// Démarre le serveur MCP stdio (Ruling Z, D22).
    Mcp(McpArgs),
    /// Mémoire durable du projet (propositions approuvées explicitement).
    Memory(MemoryArgs),
    /// Exécute le banc d'évaluation (504 runs v3 sur 24 tâches × 2 dépôts × 3 bras × 5 répétitions).
    Bench(BenchArgs),
}

#[derive(Subcommand)]
enum NotesAction {
    /// Valide toutes les notes d'un dossier.
    Validate(ValidateArgs),
    /// Cherche du savoir ancré et renvoie l'enveloppe §5.11.
    Search(SearchArgs),
}

#[derive(Args)]
struct ValidateArgs {
    /// Racine du dépôt (pour la résolution des ancres).
    #[arg(long)]
    root: PathBuf,
    /// Dossier de notes à valider.
    #[arg(long)]
    notes: PathBuf,
    /// Sortie JSON machine.
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct SearchArgs {
    /// Racine du dépôt.
    #[arg(long)]
    root: PathBuf,
    /// Dossier de notes à parcourir.
    #[arg(long)]
    notes: PathBuf,
    /// Chemins de requête, séparés par des virgules.
    #[arg(long, value_delimiter = ',')]
    paths: Vec<String>,
    /// Filtre par symbole.
    #[arg(long)]
    symbol: Option<String>,
    /// Budget d'enveloppe en octets.
    #[arg(long, default_value_t = 8192)]
    budget: usize,
    /// Sortie JSON machine (l'enveloppe §5.11 est toujours du JSON).
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct DoctorArgs {
    /// Racine du dépôt.
    #[arg(long)]
    root: PathBuf,
    /// Dossier de notes à diagnostiquer.
    #[arg(long)]
    notes: PathBuf,
    /// Sortie JSON machine.
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct CaptureArgs {
    /// Racine du dépôt.
    #[arg(long)]
    root: PathBuf,
    /// Type de la note future (decision, convention, invariant, gotcha, recipe, boundary, command).
    #[arg(long = "type")]
    note_type: String,
    /// Ancre de référence (fichier ou symbole).
    #[arg(long)]
    anchor: String,
    /// Corps de la note (mutuellement exclusif avec --file).
    #[arg(long)]
    body: Option<String>,
    /// Fichier dont lire le corps (mutuellement exclusif avec --body).
    #[arg(long)]
    file: Option<PathBuf>,
    /// Sortie JSON machine.
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct PromoteArgs {
    /// Racine du dépôt.
    #[arg(long)]
    root: PathBuf,
    /// Nom de la proposal à promouvoir (sans extension).
    proposal: String,
    /// Sortie JSON machine.
    #[arg(long)]
    json: bool,
}

#[derive(Args)]
struct McpArgs {
    /// Racine du dépôt (résolution des ancres).
    #[arg(long)]
    root: PathBuf,
    /// Dossier de notes.
    #[arg(long)]
    notes: PathBuf,
}

/// Arguments du banc d'évaluation.
#[derive(Args)]
struct BenchArgs {
    /// Chemin vers le manifeste de tâches (pilot-bench/manifest.json).
    #[arg(long, default_value = "pilot-bench/manifest.json")]
    manifest: PathBuf,
    /// Dossier de sortie pour les résultats JSONL.
    #[arg(long, default_value = "pilot-bench/results")]
    output_dir: PathBuf,
    /// Nombre de répétitions par tâche et bras.
    #[arg(long, default_value_t = 5)]
    repetitions: u32,
    /// Graine aléatoire.
    #[arg(long, default_value_t = 97443068)]
    seed: u64,
}

/// Arguments de la mémoire durable du projet.
#[derive(Args)]
struct MemoryArgs {
    #[command(subcommand)]
    action: MemoryAction,
}

#[derive(Subcommand)]
enum MemoryAction {
    /// Crée une mémoire initiale à compléter avec l'utilisateur.
    Init {
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
    /// Valide le fichier de mémoire durable.
    Validate {
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
    /// Affiche le rappel compact destiné à un agent qui reprend le travail.
    Recall {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long, default_value_t = 6000)]
        budget: usize,
    },
    /// Propose un document complet sans modifier la mémoire active.
    Propose {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[arg(long)]
        file: PathBuf,
    },
    /// Applique une proposition après approbation explicite de l'utilisateur.
    Approve {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        id: String,
        #[arg(long)]
        confirm: bool,
    },
    /// Rejette une proposition en la déplaçant dans l'archive des rejets.
    Reject {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        id: String,
    },
    /// Affiche une proposition pour revue avant approbation.
    ShowProposal {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        id: String,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    ExitCode::from(run(cli))
}

fn run(cli: Cli) -> u8 {
    match cli.cmd {
        Cmd::Notes { action } => match action {
            NotesAction::Validate(a) => cmd_validate(&a),
            NotesAction::Search(a) => cmd_search(&a),
        },
        Cmd::Doctor(a) => cmd_doctor(&a),
        Cmd::Capture(a) => cmd_capture(&a),
        Cmd::Promote(a) => cmd_promote(&a),
        Cmd::Mcp(a) => cmd_mcp(&a),
        Cmd::Memory(a) => cmd_memory(a),
        Cmd::Bench(a) => cmd_bench(&a),
    }
}

fn cmd_memory(args: MemoryArgs) -> u8 {
    let result: Result<(), Box<dyn std::error::Error>> = (|| {
        match args.action {
            MemoryAction::Init { root } => {
                let path = initialize_memory(&root)?;
                println!("{}", json!({"initialized": true, "path": path}));
            }
            MemoryAction::Validate { root } => {
                let memory = load_memory(&root)?;
                println!(
                    "{}",
                    json!({"valid": true, "schema_version": memory.schema_version})
                );
            }
            MemoryAction::Recall { root, budget } => {
                let memory = load_memory(&root)?;
                println!(
                    "{}",
                    serde_json::to_string(&render_recall(&memory, budget)?)?
                );
            }
            MemoryAction::Propose { root, file } => {
                let text = std::fs::read_to_string(&file)?;
                let memory: ProjectMemory = serde_yaml::from_str(&text)?;
                let path = propose_memory(&root, &memory)?;
                println!(
                    "{}",
                    json!({
                        "proposed": true,
                        "path": path,
                        "id": path.file_stem().unwrap_or_default().to_string_lossy(),
                        "approval_required": true
                    })
                );
            }
            MemoryAction::Approve { root, id, confirm } => {
                let path = approve_proposal(&root, &id, confirm)?;
                println!("{}", json!({"approved": true, "path": path}));
            }
            MemoryAction::Reject { root, id } => {
                let path = reject_proposal(&root, &id)?;
                println!("{}", json!({"rejected": true, "path": path}));
            }
            MemoryAction::ShowProposal { root, id } => {
                print!("{}", read_proposal(&root, &id)?);
            }
        }
        Ok(())
    })();
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("pbrain: mémoire — {e}");
            2
        }
    }
}

/// `notes validate` : 0 si toutes les notes sont valides, 1 si au moins une est
/// invalide, 2 si le dossier est illisible.
fn cmd_validate(args: &ValidateArgs) -> u8 {
    // Fichiers .md du dossier (non récursif, triés) — même convention que load_notes.
    let read_dir = match std::fs::read_dir(&args.notes) {
        Ok(rd) => rd,
        Err(e) => {
            eprintln!(
                "pbrain: lecture impossible de {}: {}",
                args.notes.display(),
                e
            );
            return 2;
        }
    };
    let mut paths: Vec<PathBuf> = read_dir
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.is_file() && p.extension().and_then(|e| e.to_str()) == Some("md"))
        .collect();
    paths.sort();

    // parse_note valide déjà le frontmatter contre le schéma D21 (validate_note en interne).
    let mut errors: Vec<String> = Vec::new();
    let mut count = 0usize;
    for path in &paths {
        count += 1;
        if let Err(e) = parse_note(path) {
            errors.push(format!("{}: {}", path.display(), e));
        }
    }

    if errors.is_empty() {
        if args.json {
            println!("{}", json!({"valid": true, "count": count, "errors": []}));
        } else {
            println!("{} note(s) valide(s)", count);
        }
        0
    } else {
        if args.json {
            println!(
                "{}",
                json!({"valid": false, "count": count, "errors": errors})
            );
        } else {
            for e in &errors {
                eprintln!("pbrain: note invalide — {}", e);
            }
        }
        1
    }
}

/// `notes search` : renvoie l'enveloppe §5.11 (toujours du JSON). Informationnel,
/// donc code de sortie 0 quel que soit le résultat.
fn cmd_search(args: &SearchArgs) -> u8 {
    let query_paths: Option<&[String]> = if args.paths.is_empty() {
        None
    } else {
        Some(&args.paths)
    };
    let resp = search_evidence(
        &args.root,
        &args.notes,
        query_paths,
        args.symbol.as_deref(),
        args.budget,
    );
    let envelope = envelope_to_json(&resp);
    println!("{}", serde_json::to_string(&envelope).unwrap());
    0
}

/// `doctor` : 0 si aucun finding, 1 si au moins un finding bloquant.
fn cmd_doctor(args: &DoctorArgs) -> u8 {
    let report = run_doctor(&args.root, &args.notes, None);

    if args.json {
        // DoctorReport n'est pas Serialize (ruling) : on construit le JSON ici,
        // en mappant IssueCode vers son snake_case stable.
        let issues: Vec<serde_json::Value> = report
            .issues
            .iter()
            .map(|i| {
                json!({
                    "code": issue_code_str(&i.code),
                    "note_id": i.note_id,
                    "message": i.message,
                })
            })
            .collect();
        println!(
            "{}",
            json!({"issues": issues, "notes_checked": report.notes_checked})
        );
    } else {
        for i in &report.issues {
            println!("[{}] {}", issue_code_str(&i.code), i.message);
        }
        if report.issues.is_empty() {
            println!("aucun finding — dépôt sain");
        }
    }

    if report.issues.is_empty() {
        0
    } else {
        1
    }
}

fn issue_code_str(code: &IssueCode) -> &'static str {
    match code {
        IssueCode::AnchorChanged => "anchor_changed",
        IssueCode::AnchorMissing => "anchor_missing",
        IssueCode::ReviewOverdue => "review_overdue",
        IssueCode::StaleProposal => "stale_proposal",
        IssueCode::AgentsMasked => "agents_masked",
        IssueCode::InvalidNotes => "invalid_notes",
    }
}

/// `capture` : écrit une proposal si le gate `capture.enabled` est vrai (D23 :
/// désactivé par défaut). 2 si le type est inconnu, le corps est manquant/dupliqué,
/// ou la capture est refusée.
fn cmd_capture(args: &CaptureArgs) -> u8 {
    let note_type = match parse_note_type(&args.note_type) {
        Some(t) => t,
        None => {
            eprintln!(
                "pbrain: type inconnu '{}' (attendu: decision, convention, invariant, gotcha, recipe, boundary, command)",
                args.note_type
            );
            return 2;
        }
    };

    let body = match (&args.body, &args.file) {
        (Some(b), None) => b.clone(),
        (None, Some(f)) => match std::fs::read_to_string(f) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("pbrain: lecture impossible de {}: {}", f.display(), e);
                return 2;
            }
        },
        (Some(_), Some(_)) => {
            eprintln!("pbrain: --body et --file sont mutuellement exclusifs");
            return 2;
        }
        (None, None) => {
            eprintln!("pbrain: --body ou --file est requis");
            return 2;
        }
    };

    let enabled = read_capture_enabled(&args.root);
    match capture_proposal(&args.root, note_type, &args.anchor, &body, enabled) {
        Ok(path) => {
            if args.json {
                println!(
                    "{}",
                    json!({"captured": true, "path": path.display().to_string()})
                );
            } else {
                println!("{}", path.display());
            }
            0
        }
        Err(e) => {
            eprintln!("pbrain: capture impossible — {}", e);
            2
        }
    }
}

fn parse_note_type(s: &str) -> Option<NoteType> {
    match s {
        "decision" => Some(NoteType::Decision),
        "convention" => Some(NoteType::Convention),
        "invariant" => Some(NoteType::Invariant),
        "gotcha" => Some(NoteType::Gotcha),
        "recipe" => Some(NoteType::Recipe),
        "boundary" => Some(NoteType::Boundary),
        "command" => Some(NoteType::Command),
        _ => None,
    }
}

/// Lit le gate `capture.enabled` depuis `<root>/project.toml`. Absent ou
/// illisible → `false` (D23 : capture désactivé par défaut).
fn read_capture_enabled(root: &Path) -> bool {
    let cfg_path = root.join("project.toml");
    let raw = match std::fs::read_to_string(&cfg_path) {
        Ok(raw) => raw,
        Err(_) => return false,
    };

    #[derive(serde::Deserialize)]
    struct ProjectCfg {
        capture: Option<CaptureCfg>,
    }
    #[derive(serde::Deserialize)]
    struct CaptureCfg {
        enabled: Option<bool>,
    }

    match toml::from_str::<ProjectCfg>(&raw) {
        Ok(cfg) => cfg.capture.and_then(|c| c.enabled).unwrap_or(false),
        Err(_) => false,
    }
}

/// `promote` : promeut une proposal en note active. 2 si la promotion échoue.
fn cmd_promote(args: &PromoteArgs) -> u8 {
    match promote_proposal(&args.root, &args.proposal) {
        Ok(path) => {
            if args.json {
                println!(
                    "{}",
                    json!({"promoted": true, "path": path.display().to_string()})
                );
            } else {
                println!("{}", path.display());
            }
            0
        }
        Err(e) => {
            eprintln!("pbrain: promotion impossible — {}", e);
            2
        }
    }
}

/// `mcp` : démarre le serveur MCP stdio (Ruling Z, D22). Le cœur pur est
/// [`pbrain_lab::shim::McpServer`] ; cet adaptateur ne fait que brancher le
/// transport stdin/stdout. 0 si la boucle se termine proprement.
fn cmd_mcp(args: &McpArgs) -> u8 {
    let server = build_mcp_server_with_roots(args.root.clone(), args.notes.clone());
    match mcp_stdio::run_stdio(&server) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("pbrain: erreur transport MCP — {}", e);
            2
        }
    }
}

/// `bench` : exécute le banc d'évaluation sur tous les dépôts cibles.
fn cmd_bench(args: &BenchArgs) -> u8 {
    // Charger le manifeste
    let manifest_content = match std::fs::read_to_string(&args.manifest) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("pbrain: lecture impossible du manifeste {}: {}", args.manifest.display(), e);
            return 2;
        }
    };

    let manifest: serde_json::Value = match serde_json::from_str(&manifest_content) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("pbrain: manifeste JSON invalide : {}", e);
            return 2;
        }
    };

    // Extraire les tâches
    let tasks_array: Vec<serde_json::Value> = match manifest.get("tasks").and_then(|t| t.as_array()) {
        Some(arr) => arr.to_vec(),
        None => {
            eprintln!("pbrain: le manifeste ne contient pas de tableau 'tasks'");
            return 2;
        }
    };

    let mut tasks: Vec<Task> = Vec::new();
    for t in tasks_array.iter() {
        let obj = match t.as_object() {
            Some(o) => o,
            None => continue,
        };
        let id = obj.get("id").and_then(|v| v.as_str()).unwrap_or("unknown").to_string();
        let repo = obj.get("repo").and_then(|v| v.as_str()).unwrap_or("unknown").to_string();
        let task_type_str = obj.get("type").and_then(|v| v.as_str()).unwrap_or("feature");
        let task_type = match task_type_str {
            "feature" => TaskType::Feature,
            "bug_fix" => TaskType::BugFix,
            "test" => TaskType::Test,
            "refactor" => TaskType::Refactor,
            "doc" => TaskType::Doc,
            _ => TaskType::Feature,
        };
        let priority = obj.get("priority").and_then(|v| v.as_str()).unwrap_or("medium").to_string();
        let base_commit = obj.get("base_commit").and_then(|v| v.as_str()).map(String::from);
        let derived_from = obj.get("derived_from").and_then(|v| v.as_object());
        let derived_from_commit = derived_from.and_then(|v| v.get("commit").and_then(|c| c.as_str())).map(String::from);

        tasks.push(Task {
            id,
            repo,
            task_type,
            priority,
            base_commit,
            derived_from_commit,
        });
    }

    let arms = vec![Arm::C, Arm::CPlusNotes, Arm::CPlusNotesLibres];

    // Dépôts cibles avec leurs chemins
    let repos: Vec<(&str, &Path)> = vec![
        ("topcoat", Path::new("/home/senroot/Documents/RUST/topcoat")),
        ("serena", Path::new("/home/senroot/Documents/RUST/serena")),
    ];

    // Créer le dossier de sortie
    let _ = std::fs::create_dir_all(&args.output_dir);

    let mut all_results: Vec<pbrain_lab::runner::RunResult> = Vec::new();
    let mut all_arm_agg: Vec<pbrain_lab::runner::ArmAggregate> = Vec::new();

    for (repo_name, repo_path) in &repos {
        let notes_dir = repo_path.join("notes");

        // Vérifier que le dossier de notes existe
        if !notes_dir.exists() {
            eprintln!("pbrain: dossier de notes introuvable : {}", notes_dir.display());
            return 2;
        }

        // Filtrer les tâches pour ce dépôt
        let repo_tasks: Vec<Task> = tasks
            .iter()
            .filter(|t| t.repo == *repo_name)
            .cloned()
            .collect();

        if repo_tasks.is_empty() {
            eprintln!("pbrain: aucune tâche pour le dépôt {}", repo_name);
            continue;
        }

        eprintln!(
            "pbrain: exécution sur {} ({} tâches × {} bras × {} répétitions)",
            repo_name,
            repo_tasks.len(),
            arms.len(),
            args.repetitions
        );

        let bench = run_all(
            &repo_tasks,
            &arms,
            args.repetitions,
            repo_path,
            &notes_dir,
            args.seed,
        );

        // Écrire les résultats JSONL pour ce dépôt
        let jsonl_path = args.output_dir.join(format!("results_{}.jsonl", repo_name));
        match write_jsonl(&bench.results, &jsonl_path) {
            Ok(()) => eprintln!(
                "pbrain: résultats écrits dans {} ({} runs)",
                jsonl_path.display(),
                bench.total_runs
            ),
            Err(e) => {
                eprintln!("pbrain: écriture impossible : {}", e);
                return 2;
            }
        }

        all_results.extend(bench.results);
        all_arm_agg.extend(bench.arms);
    }

    // Résumé global — agréger par bras sur tous les dépôts
    println!("=== Banc d'évaluation pbrain-lab — terminé ===");
    println!("Graine : {}", args.seed);
    println!("Tâches totales : {}", tasks.len());
    println!("Runs totaux : {}", all_results.len());
    println!();

    // Agrégation par bras sur tous les dépôts
    use std::collections::HashMap;
    let mut arm_map: HashMap<Arm, Vec<&pbrain_lab::runner::RunResult>> = HashMap::new();
    for r in &all_results {
        arm_map.entry(r.arm).or_default().push(r);
    }

    let mut arm_agg: Vec<(Arm, f64, f64, u32)> = Vec::new();
    for arm in &arms {
        let runs = arm_map.get(arm).cloned().unwrap_or_default();
        let total = runs.len() as f64;
        let resolved_count = runs.iter().filter(|r| r.status == pbrain_lab::runner::RunStatus::Resolved).count() as f64;
        let reg_count = runs.iter().filter(|r| r.status == pbrain_lab::runner::RunStatus::ResolvedWithAnchorRegression).count() as f64;
        let missing_count = runs.iter().filter(|r| r.anchor_missing).count() as f64;
        let resolution_rate = if total > 0.0 { (resolved_count + reg_count) / total } else { 0.0 };
        let anchor_missing_rate = if total > 0.0 { missing_count / total } else { 0.0 };
        arm_agg.push((*arm, resolution_rate, anchor_missing_rate, total as u32));

        println!(
            "Bras {:?} : résolution {:.1}%, anchor_missing {:.1}%, runs {}",
            arm,
            resolution_rate * 100.0,
            anchor_missing_rate * 100.0,
            total as u32
        );
    }

    // Calculer le gain primaire global (C+notes vs C)
    let c_rate = arm_agg
        .iter()
        .find(|(a, _, _, _)| *a == Arm::C)
        .map(|(_, rate, _, _)| *rate)
        .unwrap_or(0.0);
    let cn_rate = arm_agg
        .iter()
        .find(|(a, _, _, _)| *a == Arm::CPlusNotes)
        .map(|(_, rate, _, _)| *rate)
        .unwrap_or(0.0);
    let gain = if c_rate > 0.0 { (cn_rate - c_rate) / c_rate } else { 0.0 };

    println!();
    println!("Gain primaire (C+notes vs C) : {:.2}%", gain * 100.0);
    println!("Seuil D15 : ≥ 15% — {}", if gain >= 0.15 { "✅ Atteint" } else { "❌ Non atteint" });

    if gain >= 0.15 {
        0
    } else {
        1
    }
}
