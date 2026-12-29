//! Mémoire durable de projet indépendante du modèle utilisé.
//!
//! Les propositions sont des fichiers séparés. Seule l'action explicite
//! d'approbation remplace la mémoire active.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

const MEMORY_SCHEMA: &str = include_str!("../contracts/memory.schema.json");
const MEMORY_VERSION: &str = "pbrain-memory-v1";

#[derive(Debug)]
pub enum MemoryError {
    Io(std::io::Error),
    Parse(String),
    Schema(Vec<String>),
    SecretDetected,
    InvalidProposalId,
    ProposalNotFound(String),
    ApprovalRequired,
    AlreadyInitialized,
}

impl std::fmt::Display for MemoryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(e) => write!(f, "erreur d'E/S : {e}"),
            Self::Parse(e) => write!(f, "mémoire invalide : {e}"),
            Self::Schema(errors) => write!(
                f,
                "mémoire rejetée par le schéma :\n  - {}",
                errors.join("\n  - ")
            ),
            Self::SecretDetected => write!(f, "secret détecté : rien n'est écrit"),
            Self::InvalidProposalId => write!(f, "identifiant de proposition invalide"),
            Self::ProposalNotFound(id) => write!(f, "proposition introuvable : {id}"),
            Self::ApprovalRequired => write!(f, "approbation explicite de l'utilisateur requise"),
            Self::AlreadyInitialized => write!(f, "la mémoire du projet existe déjà"),
        }
    }
}

impl std::error::Error for MemoryError {}

impl From<std::io::Error> for MemoryError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MemoryStatus {
    Confirmed,
    Hypothesis,
    Proposed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemoryEntry {
    pub text: String,
    pub status: MemoryStatus,
    pub source: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProjectMemory {
    pub schema_version: String,
    pub objective: MemoryEntry,
    pub success_criteria: Vec<MemoryEntry>,
    pub constraints: Vec<MemoryEntry>,
    pub decisions: Vec<MemoryEntry>,
    pub current_state: MemoryEntry,
    pub progress: Vec<MemoryEntry>,
    pub next_steps: Vec<MemoryEntry>,
    pub open_questions: Vec<MemoryEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct MemoryRecall {
    pub schema_version: String,
    pub objective: MemoryEntry,
    pub success_criteria: Vec<MemoryEntry>,
    pub constraints: Vec<MemoryEntry>,
    pub decisions: Vec<MemoryEntry>,
    pub current_state: MemoryEntry,
    pub progress: Vec<MemoryEntry>,
    pub next_steps: Vec<MemoryEntry>,
    pub open_questions: Vec<MemoryEntry>,
    pub omitted_entries: usize,
    pub budget_exceeded: bool,
    pub unknowns: Vec<String>,
}

impl ProjectMemory {
    pub fn empty() -> Self {
        let initial_entry = |text: &str| MemoryEntry {
            text: text.to_string(),
            status: MemoryStatus::Hypothesis,
            source: "pbrain:memory-init — à confirmer avec l'utilisateur".to_string(),
            updated_at: chrono::Utc::now().format("%Y-%m-%d").to_string(),
        };
        Self {
            schema_version: MEMORY_VERSION.to_string(),
            objective: initial_entry("À définir avec l’utilisateur."),
            success_criteria: Vec::new(),
            constraints: Vec::new(),
            decisions: Vec::new(),
            current_state: initial_entry("Aucun état de travail enregistré."),
            progress: Vec::new(),
            next_steps: Vec::new(),
            open_questions: Vec::new(),
        }
    }

    fn validate(&self) -> Result<(), MemoryError> {
        if self.schema_version != MEMORY_VERSION {
            return Err(MemoryError::Schema(vec![format!(
                "schema_version doit être {MEMORY_VERSION}"
            )]));
        }
        let value = serde_json::to_value(self).map_err(|e| MemoryError::Parse(e.to_string()))?;
        let schema: serde_json::Value = serde_json::from_str(MEMORY_SCHEMA)
            .map_err(|e| MemoryError::Parse(format!("schéma illisible : {e}")))?;
        let validator = jsonschema::validator_for(&schema)
            .map_err(|e| MemoryError::Parse(format!("schéma invalide : {e}")))?;
        let errors = validator
            .iter_errors(&value)
            .map(|e| format!("{} : {e}", e.instance_path()))
            .collect::<Vec<_>>();
        if errors.is_empty() {
            Ok(())
        } else {
            Err(MemoryError::Schema(errors))
        }
    }

    fn check_secrets(&self) -> Result<(), MemoryError> {
        let serialized =
            serde_yaml::to_string(self).map_err(|e| MemoryError::Parse(e.to_string()))?;
        if crate::secrets::scan_secrets(&serialized).is_empty() {
            Ok(())
        } else {
            Err(MemoryError::SecretDetected)
        }
    }
}

pub fn memory_path(root: &Path) -> PathBuf {
    root.join("memory").join("project.yaml")
}

pub fn load_memory(root: &Path) -> Result<ProjectMemory, MemoryError> {
    let path = memory_path(root);
    ensure_path_within_root(root, &path)?;
    let text = std::fs::read_to_string(path)?;
    let memory: ProjectMemory =
        serde_yaml::from_str(&text).map_err(|e| MemoryError::Parse(e.to_string()))?;
    memory.validate()?;
    Ok(memory)
}

pub fn initialize_memory(root: &Path) -> Result<PathBuf, MemoryError> {
    let directory = ensure_storage_dir(root, Path::new("memory"))?;
    let path = memory_path(root);
    if path.exists() {
        return Err(MemoryError::AlreadyInitialized);
    }
    let memory = ProjectMemory::empty();
    memory.validate()?;
    let yaml = serde_yaml::to_string(&memory).map_err(|e| MemoryError::Parse(e.to_string()))?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(directory.join("project.yaml"))?;
    file.write_all(yaml.as_bytes())?;
    Ok(path)
}

pub fn render_recall(
    memory: &ProjectMemory,
    budget_bytes: usize,
) -> Result<MemoryRecall, MemoryError> {
    memory.validate()?;
    let mut recall = MemoryRecall {
        schema_version: memory.schema_version.clone(),
        objective: memory.objective.clone(),
        success_criteria: memory.success_criteria.clone(),
        constraints: memory.constraints.clone(),
        decisions: memory.decisions.clone(),
        current_state: memory.current_state.clone(),
        progress: memory.progress.clone(),
        next_steps: memory.next_steps.clone(),
        open_questions: memory.open_questions.clone(),
        omitted_entries: 0,
        budget_exceeded: false,
        unknowns: vec![
            "La mémoire est maintenue par l’agent et ne remplace pas la vérification du code.".into(),
            "MCP ne fournit pas de signal universel sur le pourcentage de contexte ou les compactages.".into(),
        ],
    };

    while encoded_size(&recall)? > budget_bytes {
        if let Some(entry) = recall.progress.pop() {
            let _ = entry;
        } else if let Some(entry) = recall.open_questions.pop() {
            let _ = entry;
        } else if let Some(entry) = recall.success_criteria.pop() {
            let _ = entry;
        } else if let Some(entry) = recall.decisions.pop() {
            let _ = entry;
        } else if let Some(entry) = recall.constraints.pop() {
            let _ = entry;
        } else if let Some(entry) = recall.next_steps.pop() {
            let _ = entry;
        } else {
            break;
        }
        recall.omitted_entries += 1;
    }
    recall.budget_exceeded = encoded_size(&recall)? > budget_bytes;
    Ok(recall)
}

fn encoded_size(recall: &MemoryRecall) -> Result<usize, MemoryError> {
    serde_json::to_vec(recall)
        .map(|bytes| bytes.len())
        .map_err(|e| MemoryError::Parse(e.to_string()))
}

pub fn propose_memory(root: &Path, memory: &ProjectMemory) -> Result<PathBuf, MemoryError> {
    memory.validate()?;
    memory.check_secrets()?;
    let directory = ensure_storage_dir(root, Path::new("memory/proposals"))?;
    let id = format!("proposal-{}", chrono::Utc::now().format("%Y%m%dT%H%M%S%fZ"));
    let path = directory.join(format!("{id}.yaml"));
    let yaml = serde_yaml::to_string(memory).map_err(|e| MemoryError::Parse(e.to_string()))?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?;
    file.write_all(yaml.as_bytes())?;
    Ok(path)
}

fn proposal_path(root: &Path, id: &str) -> Result<PathBuf, MemoryError> {
    if id.is_empty()
        || !id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        return Err(MemoryError::InvalidProposalId);
    }
    let path = root
        .join("memory")
        .join("proposals")
        .join(format!("{id}.yaml"));
    if !path.is_file() {
        return Err(MemoryError::ProposalNotFound(id.to_string()));
    }
    ensure_path_within_root(root, &path)?;
    Ok(path)
}

pub fn approve_proposal(
    root: &Path,
    id: &str,
    user_approved: bool,
) -> Result<PathBuf, MemoryError> {
    if !user_approved {
        return Err(MemoryError::ApprovalRequired);
    }
    let proposal = proposal_path(root, id)?;
    let proposed: ProjectMemory = serde_yaml::from_str(&std::fs::read_to_string(&proposal)?)
        .map_err(|e| MemoryError::Parse(e.to_string()))?;
    proposed.validate()?;
    proposed.check_secrets()?;
    let destination = memory_path(root);
    let memory_dir = ensure_storage_dir(root, Path::new("memory"))?;
    let temp = memory_dir.join(format!(
        ".project-{}.tmp",
        chrono::Utc::now().timestamp_nanos_opt().unwrap_or_default()
    ));
    let mut temp_file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)?;
    temp_file.write_all(
        serde_yaml::to_string(&proposed)
            .map_err(|e| MemoryError::Parse(e.to_string()))?
            .as_bytes(),
    )?;
    temp_file.sync_all()?;
    drop(temp_file);
    std::fs::rename(&temp, &destination)?;

    let applied = ensure_storage_dir(root, Path::new("memory/proposals/applied"))?;
    let archived = applied.join(format!("{id}.yaml"));
    std::fs::rename(proposal, archived)?;
    Ok(destination)
}

pub fn reject_proposal(root: &Path, id: &str) -> Result<PathBuf, MemoryError> {
    let proposal = proposal_path(root, id)?;
    let rejected = ensure_storage_dir(root, Path::new("memory/proposals/rejected"))?;
    let destination = rejected.join(format!("{id}.yaml"));
    std::fs::rename(proposal, &destination)?;
    Ok(destination)
}

pub fn read_proposal(root: &Path, id: &str) -> Result<String, MemoryError> {
    let path = proposal_path(root, id)?;
    Ok(std::fs::read_to_string(path)?)
}

fn ensure_storage_dir(root: &Path, relative: &Path) -> Result<PathBuf, MemoryError> {
    std::fs::create_dir_all(root)?;
    let canonical_root = root.canonicalize()?;
    let directory = root.join(relative);
    std::fs::create_dir_all(&directory)?;
    let canonical_dir = directory.canonicalize()?;
    if !canonical_dir.starts_with(canonical_root) {
        return Err(MemoryError::Parse(
            "répertoire mémoire hors de la racine du dépôt".into(),
        ));
    }
    Ok(canonical_dir)
}

fn ensure_path_within_root(root: &Path, path: &Path) -> Result<(), MemoryError> {
    let canonical_root = root.canonicalize()?;
    let canonical_path = path.canonicalize()?;
    if canonical_path.starts_with(canonical_root) {
        Ok(())
    } else {
        Err(MemoryError::Parse(
            "fichier mémoire hors de la racine du dépôt".into(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_root() -> PathBuf {
        std::env::temp_dir().join(format!(
            "pbrain-memory-test-{}",
            chrono::Utc::now().timestamp_nanos_opt().unwrap()
        ))
    }

    #[test]
    fn initialized_memory_is_explicitly_unconfigured() {
        let root = temp_root();
        initialize_memory(&root).unwrap();
        let memory = load_memory(&root).unwrap();
        assert!(memory.objective.text.contains("définir"));
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn recall_keeps_objective_and_reports_omissions() {
        let mut memory = ProjectMemory::empty();
        memory.objective.text = "Reprendre le travail sans perdre l’intention.".into();
        memory.current_state.text = "État courant.".into();
        memory.next_steps = vec![MemoryEntry {
            text: "Étape détaillée".repeat(100),
            status: MemoryStatus::Confirmed,
            source: "user".into(),
            updated_at: "2026-12-29".into(),
        }];
        let recall = render_recall(&memory, 500).unwrap();
        assert_eq!(recall.objective.text, memory.objective.text);
        assert!(recall.omitted_entries > 0);
    }

    #[test]
    fn applying_proposal_requires_explicit_approval() {
        let root = temp_root();
        initialize_memory(&root).unwrap();
        let mut changed = ProjectMemory::empty();
        changed.objective.text = "Objectif confirmé".into();
        let path = propose_memory(&root, &changed).unwrap();
        let id = path.file_stem().unwrap().to_string_lossy();
        assert!(matches!(
            approve_proposal(&root, &id, false),
            Err(MemoryError::ApprovalRequired)
        ));
        approve_proposal(&root, &id, true).unwrap();
        assert_eq!(
            load_memory(&root).unwrap().objective.text,
            "Objectif confirmé"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn secrets_are_rejected_from_proposals() {
        let root = temp_root();
        let mut memory = ProjectMemory::empty();
        memory.objective.text = ["ghp_", "abcdefghijklmnopqrstuvwxyz123456"].concat();
        assert!(matches!(
            propose_memory(&root, &memory),
            Err(MemoryError::SecretDetected)
        ));
        let _ = std::fs::remove_dir_all(root);
    }
}
