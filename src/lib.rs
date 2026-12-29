//! pbrain-lab — cœur « notes-only » de l'incrément 0.
//!
//! Les contrats (`contracts/*.json`, spec `norm-v0`, invariants §5.7) sont la
//! source de vérité language-neutral ; ce crate les *consomme*. Pas de base de
//! données, pas de graphe, pas de couche LLM (gel D20).
//!
pub mod anchors;
pub mod capture;
pub mod doctor;
pub mod mcp_stdio;
pub mod norm;
pub mod notes;
pub mod runner;
pub mod search;
pub mod secrets;
pub mod shim;

pub use notes::{load_notes, parse_note, validate_note, Note, NoteError};
pub use runner::{Arm, Task, TaskType, RunResult, ArmAggregate};