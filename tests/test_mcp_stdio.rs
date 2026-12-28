//! Smoke test du transport MCP stdio (Ruling Z, D22).
//!
//! Vérifie le bout-en-bout : un client JSON-RPC envoie `initialize`,
//! `tools/list` puis `tools/call` avec `search_evidence` ; le serveur pur
//! [`pbrain_lab::shim::McpServer`] doit répondre correctement en s'appuyant
//! sur le fixture [`tests/fixture_repo`]. On ne dépend pas de `rmcp` : le
//! transport est fait main au-dessus du cœur pur.

use pbrain_lab::mcp_stdio::handle_message;
use pbrain_lab::shim::build_mcp_server_with_roots;
use serde_json::{json, Value};
use std::path::PathBuf;

fn fixture_roots() -> (PathBuf, PathBuf) {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixture_repo");
    let notes = root.join("notes");
    (root, notes)
}

fn initialize_msg(id: i64) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "initialize",
        "params": {
            "protocolVersion": "2024-11-05",
            "capabilities": {},
            "clientInfo": { "name": "smoke-test", "version": "0.0.0" }
        }
    })
}

fn tools_list_msg(id: i64) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "method": "tools/list", "params": {} })
}

fn tools_call_msg(id: i64, name: &str, arguments: Value) -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": id,
        "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })
}

#[test]
fn mcp_stdio_smoke_initialize_then_tools_list_then_call() {
    let (root, notes) = fixture_roots();
    let server = build_mcp_server_with_roots(root, notes);

    // 1. initialize → renvoie serverInfo + capabilities.
    let init = handle_message(&server, &initialize_msg(1)).expect("réponse initialize");
    assert_eq!(init["jsonrpc"], "2.0");
    assert_eq!(init["id"], 1);
    assert!(init["result"]["serverInfo"]["name"].is_string(), "serverInfo.name");
    assert!(init["result"]["capabilities"]["tools"].is_object(), "capabilities.tools");

    // 2. tools/list → expose `search_evidence` avec un inputSchema.
    let list = handle_message(&server, &tools_list_msg(2)).expect("réponse tools/list");
    let tools = list["result"]["tools"].as_array().expect("tools[]");
    assert_eq!(tools.len(), 1, "exactement un outil");
    let tool = &tools[0];
    assert_eq!(tool["name"], "search_evidence");
    assert!(tool["description"].is_string(), "description présente");
    assert_eq!(tool["inputSchema"]["type"], "object", "inputSchema type=object");

    // 3. tools/call search_evidence → enveloppe §5.3 avec results.
    let call = handle_message(
        &server,
        &tools_call_msg(3, "search_evidence", json!({ "query": "authentification" })),
    )
    .expect("réponse tools/call");
    assert_eq!(call["id"], 3);
    let content = call["result"]["content"].as_array().expect("content[]");
    assert!(!content.is_empty(), "content non vide");
    // Le texte retourné est l'enveloppe JSON §5.3 ; elle doit se parser.
    let envelope: Value =
        serde_json::from_str(content[0]["text"].as_str().expect("text")).expect("enveloppe JSON");
    assert_eq!(envelope["contract_version"], "response-v0.1");
    assert_eq!(envelope["status"], "VERIFIED_AT_READ");
    // unknowns ne doit JAMAIS être vide (§5.3 / invariant I4).
    assert!(envelope["unknowns"].as_array().map_or(false, |u| !u.is_empty()), "unknowns non vides");
    // Le fixture a une note `decision` active sur src/auth → au moins un hit.
    let results = envelope["results"].as_array().expect("results[]");
    assert!(!results.is_empty(), "au moins un résultat pour 'authentification'");
    assert!(results[0]["id"].is_string(), "hit.id présent");
    // Le fixture a une ancre avec hash obsolète (zéros) => Changed => Warning.
    // anchor_status est l'un des trois drapeaux (§5.11), jamais vide.
    let flag = results[0]["anchor_status"].as_str().expect("anchor_status");
    assert!(matches!(flag, "ok" | "warning" | "broken"), "anchor_status inattendu: {flag}");
}

#[test]
fn mcp_stdio_unknown_method_returns_error() {
    let (root, notes) = fixture_roots();
    let server = build_mcp_server_with_roots(root, notes);
    let resp = handle_message(
        &server,
        &json!({ "jsonrpc": "2.0", "id": 9, "method": "bogus/method", "params": {} }),
    );
    // Une méthode inconnue doit produire une réponse d'erreur JSON-RPC,
    // jamais un panic.
    let resp = resp.expect("réponse même pour méthode inconnue");
    assert!(resp["error"].is_object(), "objet error présent : {}", resp);
}
