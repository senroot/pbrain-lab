//! Tâche 5 — `search_evidence` + enveloppe de réponse §5.11.
//!
//! Le shim MCP délègue à cette fonction pure et testable. L'enveloppe de
//! réponse est décrite par `contracts/response.schema.json` (contrat figé,
//! enum 8 statuts — divergence #6). Le shim ne prétend **pas** vérifier
//! l'intégralité du dépôt : seulement les ancres des notes (D17) — d'où
//! l'inconnue explicite « anchor-only ».
//!
//! Politique de troncature (§5.11) : les `results` sont tronqués en premier ;
//! `status`, `unknowns`, `next_actions` et les avertissements ne sont jamais
//! supprimés.

use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::anchors::{resolve_anchor, AnchorStatus};
use crate::notes::{note_body, parse_note, Note};

/// Version du contrat de réponse (enveloppe §5.11).
const CONTRACT_VERSION: &str = "response-v0.1";

/// Statut de la réponse — enum **fermé** à 8 valeurs (divergence #6),
/// sérialisé `SCREAMING_SNAKE_CASE` (contrat §5.11). Seuls `VerifiedAtRead`,
/// `Partial`, `Error` et `NotFound` sont produits en incrément 0 ; les autres
/// font partie du contrat figé (scénarios futures : snapshot, indexation…).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ResponseStatus {
    /// Les fichiers couverts, au moment de la vérification, correspondent au snapshot servi.
    VerifiedAtRead,
    /// Le snapshot a changé depuis la vérification.
    SnapshotChanged,
    /// Réponse périmée.
    Stale,
    /// Réponse partielle (troncature à budget serré).
    Partial,
    /// Indexation en cours.
    Indexing,
    /// Erreur (chargement/validation des notes impossible).
    Error,
    /// Aucune note ne correspond.
    NotFound,
    /// Ré-ancrage ambigu : revue humaine requise (D20/Q3).
    Ambiguous,
}

/// Drapeau de fraîcheur d'ancre par résultat servi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorFlag {
    /// Toutes les ancres sont `Exact`.
    Ok,
    /// Au moins une ancre `Changed`/`Moved`/`Ambiguous`.
    Warning,
    /// Au moins une ancre `Missing` (servie avec drapeau, jamais silencieuse).
    Broken,
}

/// Méthode de vérification d'une ancre.
///
/// **Ruling S** : le plan référence `AnchorCheckMethod` sans le définir (trou de
/// plan). Défini ici : `Hash` (l'ancre porte un hash `norm-v0`), `Path` (ancre
/// sans hash), `NotChecked` (note sans ancre).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum AnchorCheckMethod {
    /// Comparaison de hash via `resolve_anchor`.
    Hash,
    /// Existence du chemin uniquement (ancre sans hash).
    Path,
    /// Ancre non vérifiée (note sans ancre).
    NotChecked,
}

/// Une note servie comme résultat de recherche.
///
/// **Ruling T** : les types des champs non typés par le plan sont fixes ici —
/// `id`/`ntype`/`status`/`title`/`body`/`path` : `String` ; `score` : `f64` ;
/// `scope`/`anchors` : `Vec<String>`. `ntype`/`status` sont la sérialisation
/// `snake_case` de [`crate::notes::NoteType`]/[`crate::notes::NoteStatus`].
#[derive(Debug, Clone, Serialize)]
pub struct NoteHit {
    pub id: String,
    pub ntype: String,
    pub status: String,
    pub title: String,
    pub score: f64,
    pub scope: Vec<String>,
    pub anchors: Vec<String>,
    pub anchor_status: AnchorFlag,
    pub anchor_check_method: AnchorCheckMethod,
    pub body: String,
    pub path: String,
}

/// Enveloppe de réponse §5.11 (contrat `response-v0.1`).
#[derive(Debug, Clone, Serialize)]
pub struct Response {
    pub contract_version: String,
    pub status: ResponseStatus,
    pub verified_at: String,
    pub query: String,
    pub results: Vec<NoteHit>,
    pub omitted_results: usize,
    pub unknowns: Vec<String>,
    pub next_actions: Vec<String>,
}

/// Cherche du savoir ancré (notes, décisions, pièges) et renvoie l'enveloppe
/// §5.11. Fonction pure testable ; le shim MCP (Tâche 7) y délègue.
pub fn search_evidence(
    repo_root: &Path,
    notes_dir: &Path,
    query_paths: Option<&[String]>,
    symbol: Option<&str>,
    budget_bytes: usize,
) -> Response {
    // Scan du dossier de notes (non récursif, trié) avec chemin source + corps.
    let scanned = match scan_notes(notes_dir) {
        Ok(list) => list,
        Err(_) => return error_response(query_paths, symbol),
    };

    // Filtrage déterministe.
    let matched: Vec<(PathBuf, Note, String)> = scanned
        .into_iter()
        .filter(|(_, note, body)| {
            matches!(
                note.status,
                crate::notes::NoteStatus::Active
                    | crate::notes::NoteStatus::NeedsReview
                    | crate::notes::NoteStatus::Conflict
            ) && matches_query(note, body, query_paths, symbol)
        })
        .collect();

    // Classement déterministe : score décroissant, puis id croissant.
    let mut ranked = matched;
    ranked.sort_by(|a, b| {
        let sa = score_note(&a.1, query_paths, symbol);
        let sb = score_note(&b.1, query_paths, symbol);
        sb.partial_cmp(&sa)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.1.id.cmp(&b.1.id))
    });

    // Construction des hits + troncature au budget (results tronqués en premier).
    let mut hits: Vec<NoteHit> = Vec::new();
    let mut omitted = 0usize;
    let mut used = 0usize;
    for (path, note, body) in ranked {
        let hit = build_hit(repo_root, &path, &note, &body, query_paths, symbol);
        // Une note `Broken` n'est servie que si son corps est présent (plan) ;
        // sinon elle est omise (jamais servie silencieusement).
        if hit.anchor_status == AnchorFlag::Broken && hit.body.is_empty() {
            continue;
        }
        let size = serde_json::to_string(&hit).map(|s| s.len()).unwrap_or(0);
        if used + size <= budget_bytes {
            used += size;
            hits.push(hit);
        } else {
            omitted += 1;
        }
    }

    let has_unverified_results = hits
        .iter()
        .any(|hit| hit.anchor_status != AnchorFlag::Ok || hit.status != "active");
    let status = if omitted > 0 || has_unverified_results {
        ResponseStatus::Partial
    } else if hits.is_empty() {
        ResponseStatus::NotFound
    } else {
        ResponseStatus::VerifiedAtRead
    };

    Response {
        contract_version: CONTRACT_VERSION.to_string(),
        status,
        verified_at: now_rfc3339(),
        query: build_query(query_paths, symbol),
        results: hits,
        omitted_results: omitted,
        unknowns: vec![
            "la couverture ne vérifie que les ancres des notes, pas l'intégralité du dépôt (anchor-only)"
                .to_string(),
            if has_unverified_results {
                "au moins une note servie est périmée, en conflit ou possède une ancre dégradée; ne pas la traiter comme une preuve vérifiée".to_string()
            } else {
                "le statut VERIFIED_AT_READ confirme les ancres des notes servies, pas l'exhaustivité ni la justesse de leur contenu".to_string()
            },
        ],
        next_actions: vec![
            "les résultats sont des résumés ; lire les fichiers ancrés avant modification".to_string(),
        ],
    }
}

/// Sérialise l'enveloppe de réponse en `serde_json::Value`.
pub fn envelope_to_json(r: &Response) -> serde_json::Value {
    serde_json::to_value(r).expect("la réponse sérialise toujours")
}

/// Horodatage ISO 8601 UTC (seconde, suffixe `Z`).
fn now_rfc3339() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// Scanne `notes_dir` (non récursif, trié) en associant chaque note à son
/// chemin source et à son corps Markdown.
///
/// **Ruling U** : `load_notes` (Tâche 1) ne renvoie ni chemin ni corps, or
/// Scanne `notes_dir` de manière récursive en associant chaque note à son
/// chemin source et à son corps Markdown.
///
/// **Ruling U** : `load_notes` (Tâche 1) ne renvoie ni chemin ni corps, or
/// `NoteHit.path`/`.body` exigeent le chemin réel et le corps. On fait donc un
/// scan via `parse_note` + [`note_body`] (tous deux Tâche 1). Strict : une note
/// invalide fait échouer l'ensemble (philosophie Tâche 1).
fn scan_notes(notes_dir: &Path) -> Result<Vec<(PathBuf, Note, String)>, String> {
    let mut out: Vec<(PathBuf, Note, String)> = Vec::new();
    scan_notes_recursive(notes_dir, &mut out)?;
    out.sort_by_key(|(p, _, _)| p.clone());
    Ok(out)
}

/// Parcours récursif d'un dossier de notes.
fn scan_notes_recursive(
    dir: &Path,
    out: &mut Vec<(PathBuf, Note, String)>,
) -> Result<(), String> {
    let mut entries = std::fs::read_dir(dir)
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    entries.sort_by_key(|e| e.path());

    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            scan_notes_recursive(&path, out)?;
        } else if path.is_file() && path.extension().and_then(|e| e.to_str()) == Some("md") {
            let note = parse_note(&path).map_err(|e| e.to_string())?;
            let body = note_body(&path).map_err(|e| e.to_string())?;
            out.push((path, note, body));
        }
    }
    Ok(())
}

/// Construit le [`NoteHit`] d'une note (résolution d'ancres via Tâche 3).
fn build_hit(
    repo_root: &Path,
    path: &Path,
    note: &Note,
    body: &str,
    query_paths: Option<&[String]>,
    symbol: Option<&str>,
) -> NoteHit {
    let mut any_missing = false;
    let mut any_warning = false;
    for anchor in &note.anchors {
        let result = resolve_anchor(
            repo_root,
            &anchor.r#ref,
            anchor.anchor_kind,
            anchor.hash.as_deref(),
        );
        match result.status {
            AnchorStatus::Exact => {}
            AnchorStatus::Missing => any_missing = true,
            _ => any_warning = true, // Changed, Moved, Ambiguous
        }
    }
    let anchor_status = if any_missing {
        AnchorFlag::Broken
    } else if any_warning {
        AnchorFlag::Warning
    } else {
        AnchorFlag::Ok
    };
    let has_hash = note.anchors.iter().any(|a| a.hash.is_some());
    let anchor_check_method = if has_hash {
        AnchorCheckMethod::Hash
    } else if note.anchors.is_empty() {
        AnchorCheckMethod::NotChecked
    } else {
        AnchorCheckMethod::Path
    };

    NoteHit {
        id: note.id.clone(),
        ntype: enum_to_string(&note.ntype),
        status: enum_to_string(&note.status),
        title: derive_title(body, &note.id),
        score: score_note(note, query_paths, symbol),
        scope: note.scope.paths.clone(),
        anchors: note.anchors.iter().map(|a| a.r#ref.clone()).collect(),
        anchor_status,
        anchor_check_method,
        body: body.to_string(),
        path: path.to_string_lossy().to_string(),
    }
}

/// Sérialise un enum `snake_case` en `String` (ex. `NoteType::Decision` → `"decision"`).
fn enum_to_string<T: Serialize>(value: &T) -> String {
    serde_json::to_value(value)
        .ok()
        .and_then(|v| v.as_str().map(String::from))
        .unwrap_or_default()
}

/// Dérive le titre d'une note : premier heading Markdown (`# ...`), sinon l'`id`.
fn derive_title(body: &str, id: &str) -> String {
    for line in body.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') {
            return trimmed.trim_start_matches('#').trim().to_string();
        }
    }
    id.to_string()
}

/// Filtre déterministe : portée (si `query_paths`) et symbole (si `symbol`).
fn matches_query(
    note: &Note,
    body: &str,
    query_paths: Option<&[String]>,
    symbol: Option<&str>,
) -> bool {
    let path_ok = match query_paths {
        Some(qp) if !qp.is_empty() => note.scope.paths.iter().any(|p| {
            qp.iter()
                .any(|q| p == q || p.starts_with(q) || q.starts_with(p))
        }),
        _ => true,
    };
    let sym_ok = match symbol {
        Some(sym) => {
            note.anchors.iter().any(|a| a.r#ref.contains(sym))
                || note.id.contains(sym)
                || body.contains(sym)
        }
        None => true,
    };
    path_ok && sym_ok
}

/// Score déterministe (Qwen B.3, simplifié pour l'incrément 0) : base +
/// proximité de portée + proximité d'ancre. Le classement par type/fraîcheur
/// est différé (hors périmètre incrément 0).
fn score_note(note: &Note, query_paths: Option<&[String]>, symbol: Option<&str>) -> f64 {
    let mut score = 1.0;
    if let Some(qp) = query_paths {
        if !qp.is_empty()
            && note.scope.paths.iter().any(|p| {
                qp.iter()
                    .any(|q| p == q || p.starts_with(q) || q.starts_with(p))
            })
        {
            score += 3.0;
        }
    }
    if let Some(sym) = symbol {
        if note.anchors.iter().any(|a| a.r#ref.contains(sym)) {
            score += 2.0;
        }
    }
    score
}

/// Représentation textuelle de la requête (champ `query` de l'enveloppe).
fn build_query(query_paths: Option<&[String]>, symbol: Option<&str>) -> String {
    let paths = query_paths.map(|qp| qp.join(",")).unwrap_or_default();
    match (paths.is_empty(), symbol) {
        (false, Some(s)) => format!("{paths}#{s}"),
        (false, None) => paths,
        (true, Some(s)) => s.to_string(),
        (true, None) => String::new(),
    }
}

/// Réponse d'erreur (chargement/validation des notes impossible).
fn error_response(query_paths: Option<&[String]>, symbol: Option<&str>) -> Response {
    Response {
        contract_version: CONTRACT_VERSION.to_string(),
        status: ResponseStatus::Error,
        verified_at: now_rfc3339(),
        query: build_query(query_paths, symbol),
        results: Vec::new(),
        omitted_results: 0,
        unknowns: vec!["les notes n'ont pas pu être chargées ou validées".to_string()],
        next_actions: Vec::new(),
    }
}
