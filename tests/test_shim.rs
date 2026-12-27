// tests/test_shim.rs
use pbrain_lab::shim::{build_mcp_server, tool_schema_bytes, TOOL_SCHEMA};

#[test]
fn exposes_exactly_one_tool() {
    // D22 : surface MVP = search_evidence seul (lecture seule)
    let server = build_mcp_server();
    assert_eq!(server.tool_count(), 1);
}

#[test]
fn tool_description_is_a_prompt() {
    // §5.11 : la description indique quand appeler et quand escalader
    assert!(TOOL_SCHEMA.contains("BEFORE modifying code"));
    assert!(TOOL_SCHEMA.contains("Does NOT replace reading the code"));
}

#[test]
fn schema_budget_within_600_tokens() {
    // D22 : proxy 2400 octets ≈ 600 tokens (tokenizer réel en CI phase 3)
    assert!(tool_schema_bytes() <= 2400,
        "schéma trop gros: {} octets", tool_schema_bytes());
}
