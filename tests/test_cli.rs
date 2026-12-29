//! Tests CLI (Tâche 8) — codes de sortie 0/1/2 + `--json`.
//!
//! `assert_cmd`/`predicates` ne sont pas disponibles hors-ligne dans le registre
//! local ; on utilise donc `std::process::Command` directement. L'acceptation est
//  identique : le binaire `pbrain` (CARGO_BIN_EXE_pbrain) rend les bons codes.

use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_pbrain"))
}

#[test]
fn notes_validate_ok_exits_0() {
    let out = bin()
        .args([
            "notes",
            "validate",
            "--root",
            "tests/fixture_repo",
            "--notes",
            "tests/fixture_repo/notes",
            "--json",
        ])
        .output()
        .expect("le binaire pbrain doit s'exécuter");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stdout={}",
        String::from_utf8_lossy(&out.stdout)
    );
}

#[test]
fn doctor_with_blocking_findings_exits_1() {
    let out = bin()
        .args([
            "doctor",
            "--root",
            "tests/fixture_repo",
            "--notes",
            "tests/fixture_repo/notes",
            "--json",
        ])
        .output()
        .expect("le binaire pbrain doit s'exécuter");
    assert_eq!(
        out.status.code(),
        Some(1),
        "stdout={}",
        String::from_utf8_lossy(&out.stdout)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("stdout JSON valide");
    assert!(v["issues"].is_array());
}

#[test]
fn bad_usage_exits_2() {
    // `notes validate` sans --root/--notes → erreur d'usage clap → code 2.
    let out = bin().args(["notes", "validate"]).output().expect("run");
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn memory_init_validate_and_recall_work_from_cli() {
    let root = std::env::temp_dir().join(format!(
        "pbrain-cli-memory-{}",
        chrono::Utc::now().timestamp_nanos_opt().unwrap()
    ));
    let root_arg = root.to_string_lossy().to_string();
    let init = bin()
        .args(["memory", "init", "--root", &root_arg])
        .output()
        .expect("pbrain memory init");
    assert_eq!(init.status.code(), Some(0));

    let validate = bin()
        .args(["memory", "validate", "--root", &root_arg])
        .output()
        .expect("pbrain memory validate");
    assert_eq!(validate.status.code(), Some(0));

    let recall = bin()
        .args(["memory", "recall", "--root", &root_arg])
        .output()
        .expect("pbrain memory recall");
    assert_eq!(recall.status.code(), Some(0));
    let json: serde_json::Value = serde_json::from_slice(&recall.stdout).unwrap();
    assert!(json["objective"]["text"]
        .as_str()
        .unwrap()
        .contains("définir"));
    let _ = std::fs::remove_dir_all(root);
}

/// Remonte récursivement tous les chemins de clés (feuilles) d'une table TOML.
fn collect_key_paths(value: &toml::Value, prefix: &str, out: &mut Vec<String>) {
    if let Some(table) = value.as_table() {
        for (key, child) in table {
            let path = if prefix.is_empty() {
                key.clone()
            } else {
                format!("{prefix}.{key}")
            };
            collect_key_paths(child, &path, out);
        }
    } else if !prefix.is_empty() {
        out.push(prefix.to_string());
    }
}

/// Vrai si `root` fournit bien le chemin de clés point-notation donné.
fn has_key_path(root: &toml::Value, path: &str) -> bool {
    let mut current = root;
    for segment in path.split('.') {
        match current.as_table().and_then(|t| t.get(segment)) {
            Some(next) => current = next,
            None => return false,
        }
    }
    true
}

/// Brief Tâche 8, étape 3 : `contracts/project.schema.toml` doit être validé
/// contre `tests/fixture_repo/project.toml` — la fixture est une instance valide
/// du schéma minimal (toute clé déclarée par le schéma doit exister dans la fixture).
#[test]
fn fixture_project_toml_validates_against_schema() {
    let schema_src =
        std::fs::read_to_string("contracts/project.schema.toml").expect("lire le schéma");
    let fixture_src = std::fs::read_to_string("tests/fixture_repo/project.toml")
        .expect("lire la fixture project.toml");

    let schema: toml::Value = toml::from_str(&schema_src).expect("schéma TOML valide");
    let fixture: toml::Value = toml::from_str(&fixture_src).expect("fixture TOML valide");

    let mut paths = Vec::new();
    collect_key_paths(&schema, "", &mut paths);
    assert!(
        !paths.is_empty(),
        "le schéma minimal doit déclarer au moins une clé"
    );

    for path in &paths {
        assert!(
            has_key_path(&fixture, path),
            "la fixture doit fournir la clé déclarée par le schéma : {path}"
        );
    }
}
