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
use pbrain_lab::notes::NoteType;
use pbrain_lab::search::{envelope_to_json, search_evidence};
use pbrain_lab::shim::build_mcp_server_with_roots;
use pbrain_lab::parse_note;
use serde_json::json;

#[derive(Parser)]
#[command(name = "pbrain", version, about = "pbrain — cœur « notes-only » (Tâche 8)")]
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
    }
}

/// `notes validate` : 0 si toutes les notes sont valides, 1 si au moins une est
/// invalide, 2 si le dossier est illisible.
fn cmd_validate(args: &ValidateArgs) -> u8 {
    // Fichiers .md du dossier (non récursif, triés) — même convention que load_notes.
    let read_dir = match std::fs::read_dir(&args.notes) {
        Ok(rd) => rd,
        Err(e) => {
            eprintln!("pbrain: lecture impossible de {}: {}", args.notes.display(), e);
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
            println!("{}", json!({"valid": false, "count": count, "errors": errors}));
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