//! Adaptateur de transport MCP au-dessus du cœur pur [`crate::shim::McpServer`].
//!
//! Ruling Z (D22) : `rmcp` 3.17.0 n'expose ni type `Server` ni `tool_count()`
//! synchrone (`list_tools` est async et exige un `RequestContext`) ; le plan
//! (l.557) sanctionne donc le repli « serveur JSON-RPC stdio fait main ». Ce
//! module est la couche fine de transport : il lit des messages JSON-RPC 2.0
//! ligne à ligne sur stdin, les route vers [`crate::shim::McpServer::call_tool`]
//! et les méthodes MCP (`initialize`, `tools/list`, `ping`), puis écrit une
//! réponse par ligne sur stdout.
//!
//! Le dispatch (`handle_message`) est pur — aucune I/O — donc testable sans
//! processus enfant. Gel D20 respecté : aucun réseau, uniquement stdin/stdout.

use serde_json::{json, Value};

use crate::shim::{self, McpServer};

/// Version de protocole MCP par défaut si le client n'en annonce aucune.
const DEFAULT_PROTOCOL_VERSION: &str = "2024-11-05";

/// Codes d'erreur JSON-RPC 2.0 utilisés par cet adaptateur.
const PARSE_ERROR: i64 = -32700;
const INVALID_REQUEST: i64 = -32600;
const METHOD_NOT_FOUND: i64 = -32601;
const INVALID_PARAMS: i64 = -32602;

/// Réponse JSON-RPC 2.0 successful.
fn ok_response(id: Value, result: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

/// Réponse JSON-RPC 2.0 d'erreur.
fn error_response(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}

/// Route un message JSON-RPC 2.0 reçu et produit la réponse à renvoyer.
///
/// Renvoie `None` pour une notification (aucune réponse attendue) ou pour un
/// message sans `id` (pas de réponse corrélée possible). Pour toute requête
/// (`id` présent), une réponse est toujours produite.
pub fn handle_message(server: &McpServer, msg: &Value) -> Option<Value> {
    // Exige la version JSON-RPC 2.0.
    if msg.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return msg
            .get("id")
            .cloned()
            .map(|id| error_response(id, INVALID_REQUEST, "jsonrpc doit valoir \"2.0\""));
    }

    let method = msg.get("method").and_then(Value::as_str)?;
    let params = msg.get("params").cloned();
    let id = msg.get("id").cloned();

    match method {
        // Handshake d'initialisation : capacités + identité serveur.
        "initialize" => {
            let protocol = params
                .as_ref()
                .and_then(|p| p.get("protocolVersion"))
                .and_then(Value::as_str)
                .unwrap_or(DEFAULT_PROTOCOL_VERSION)
                .to_string();
            id.map(|id| {
                ok_response(
                    id,
                    json!({
                        "protocolVersion": protocol,
                        "capabilities": { "tools": {} },
                        "serverInfo": { "name": "pbrain", "version": env!("CARGO_PKG_VERSION") }
                    }),
                )
            })
        }
        // Notification de fin d'initialisation : aucune réponse.
        "notifications/initialized" => None,
        // Ping : réponse vide.
        "ping" => id.map(|id| ok_response(id, json!({}))),
        // Recherche d'évidence et mémoire durable portable.
        "tools/list" => id.map(|id| {
            ok_response(
                id,
                json!({
                    "tools": [
                        {
                            "name": "search_evidence",
                            "description": shim::TOOL_SCHEMA,
                            "inputSchema": shim::search_evidence_input_schema()
                        },
                        {
                            "name": "memory_recall",
                            "description": "Load the compact, persistent project objective, constraints, decisions, current state, and next steps before starting or resuming work. MCP cannot detect context compaction automatically.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "budget_bytes": {"type": "integer", "minimum": 256, "description": "Maximum recall payload size in bytes."}
                                },
                                "additionalProperties": false
                            }
                        },
                        {
                            "name": "memory_propose",
                            "description": "Validate and save a proposed complete project-memory document without changing the active memory. Show it to the user and obtain explicit approval before calling memory_apply.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "memory": {"type": "object", "description": "Complete pbrain-memory-v1 document."}
                                },
                                "required": ["memory"],
                                "additionalProperties": false
                            }
                        },
                        {
                            "name": "memory_apply",
                            "description": "Apply a previously reviewed memory proposal only after the user explicitly approved it in this interaction. Set user_approved=true only after that approval.",
                            "inputSchema": {
                                "type": "object",
                                "properties": {
                                    "proposal_id": {"type": "string"},
                                    "user_approved": {"type": "boolean"}
                                },
                                "required": ["proposal_id", "user_approved"],
                                "additionalProperties": false
                            }
                        }
                    ]
                }),
            )
        }),
        // Appel d'outil : délègue au cœur pur [`McpServer::call_tool`].
        "tools/call" => {
            let name = params
                .as_ref()
                .and_then(|p| p.get("name"))
                .and_then(Value::as_str);
            let arguments = params
                .as_ref()
                .and_then(|p| p.get("arguments"))
                .cloned()
                .unwrap_or_else(|| json!({}));
            id.map(|id| match name {
                Some(name) => match server.call_tool(name, &arguments) {
                    Ok(result) => ok_response(
                        id,
                        json!({
                            "content": [{ "type": "text", "text": result.to_string() }],
                            "isError": false
                        }),
                    ),
                    Err(e) => ok_response(
                        id,
                        json!({
                            "content": [{ "type": "text", "text": e.to_string() }],
                            "isError": true
                        }),
                    ),
                },
                None => error_response(id, INVALID_PARAMS, "tools/call requiert `name`"),
            })
        }
        // Méthode inconnue.
        _ => id.map(|id| error_response(id, METHOD_NOT_FOUND, "méthode inconnue")),
    }
}

/// Boucle stdio : lit stdin ligne à ligne, dispatche, écrit stdout.
///
/// Chaque message JSON-RPC 2.0 est termindé par `\n`. Les lignes vides sont
/// ignorées. Un JSON invalide renvoie une erreur de parse (id `null`).
pub fn run_stdio(server: &McpServer) -> std::io::Result<()> {
    use std::io::{BufRead, Write};
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => handle_message(server, &msg),
            Err(_) => Some(json!({
                "jsonrpc": "2.0",
                "id": null,
                "error": { "code": PARSE_ERROR, "message": "parse error" }
            })),
        };
        if let Some(resp) = response {
            writeln!(out, "{resp}")?;
            out.flush()?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server() -> McpServer {
        shim::build_mcp_server()
    }

    #[test]
    fn initialize_repond_avec_version_et_identite() {
        let msg = json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": { "protocolVersion": "2024-11-05", "capabilities": {},
                        "clientInfo": { "name": "test", "version": "0" } }
        });
        let resp = handle_message(&server(), &msg).expect("réponse requise");
        assert_eq!(resp["jsonrpc"], "2.0");
        assert_eq!(resp["id"], 1);
        assert_eq!(resp["result"]["protocolVersion"], "2024-11-05");
        assert_eq!(resp["result"]["serverInfo"]["name"], "pbrain");
        assert!(resp["result"]["capabilities"]["tools"].is_object());
    }

    #[test]
    fn tools_list_expose_search_and_memory_tools() {
        let msg = json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/list" });
        let resp = handle_message(&server(), &msg).expect("réponse requise");
        let tools = resp["result"]["tools"]
            .as_array()
            .expect("tableau d'outils");
        assert_eq!(tools.len(), 4);
        for name in [
            "search_evidence",
            "memory_recall",
            "memory_propose",
            "memory_apply",
        ] {
            let tool = tools.iter().find(|t| t["name"] == name).expect(name);
            assert_eq!(tool["inputSchema"]["type"], "object");
        }
    }

    #[test]
    fn notification_initialized_sans_reponse() {
        let msg = json!({ "jsonrpc": "2.0", "method": "notifications/initialized" });
        assert!(handle_message(&server(), &msg).is_none());
    }

    #[test]
    fn ping_repond_resultat_vide() {
        let msg = json!({ "jsonrpc": "2.0", "id": 3, "method": "ping" });
        let resp = handle_message(&server(), &msg).expect("réponse requise");
        assert!(resp["result"].is_object());
    }

    #[test]
    fn methode_inconnue_erreur_method_not_found() {
        let msg = json!({ "jsonrpc": "2.0", "id": 4, "method": "inconnu" });
        let resp = handle_message(&server(), &msg).expect("réponse requise");
        assert_eq!(resp["error"]["code"], METHOD_NOT_FOUND);
    }

    #[test]
    fn tools_call_outil_inconnu_is_error_vrai() {
        let msg = json!({
            "jsonrpc": "2.0", "id": 5, "method": "tools/call",
            "params": { "name": "outil_inconnu", "arguments": {} }
        });
        let resp = handle_message(&server(), &msg).expect("réponse requise");
        assert_eq!(resp["result"]["isError"], true);
    }

    #[test]
    fn tools_call_sans_name_erreur_invalid_params() {
        let msg = json!({
            "jsonrpc": "2.0", "id": 6, "method": "tools/call",
            "params": { "arguments": {} }
        });
        let resp = handle_message(&server(), &msg).expect("réponse requise");
        assert_eq!(resp["error"]["code"], INVALID_PARAMS);
    }

    #[test]
    fn jsonrpc_manquant_erreur_invalid_request() {
        let msg = json!({ "id": 7, "method": "ping" });
        let resp = handle_message(&server(), &msg).expect("réponse requise");
        assert_eq!(resp["error"]["code"], INVALID_REQUEST);
    }
}
