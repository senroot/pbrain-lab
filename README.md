# pbrain-lab

Squelette notes-only (incrément 0) — voir docs/superpowers/plans/2026-12-25-pbrain-lab-core-rust.md dans brain-research.

## Transport MCP (stdio)

Le binaire `pbrain` expose un serveur MCP (Model Context Protocol) via le transport **stdio** (JSON-RPC 2.0 par entrée/sortie standard). C'est le point d'entrée unique pour qu'un agent MCP consomme la base de connaissance.

### Lancer le serveur

```sh
pbrain mcp --root <racine_du_repo> --notes <dossier_notes>
```

Le serveur lit les requêtes JSON-RPC sur stdin et écrit les réponses sur stdout. Une seule ligne JSON par message (pas de couleur, pas de télémétrie).

### Outil exposé

- `search_evidence` : recherche dans les notes ancrées. Paramètres : `query` (string), `paths` (optionnel, liste de chemins), `budget_bytes` (optionnel, défaut 8000). Retourne l'enveloppe `response-v0.1` (voir `contracts/`).

### Implémentation

- `src/mcp_stdio.rs` : transport stdio minimal (JSON-RPC 2.0, méthodes `initialize`, `tools/list`, `tools/call`).
- `src/shim.rs` : cœur MCP pur (`McpServer`, `call_tool`, schéma d'outil), indépendant du transport.
- `src/main.rs` : sous-commande `mcp` qui câble le transport au cœur.

### Gel D20

Aucun réseau, aucune télémétrie, aucun moteur de faits, SQLite, tree-sitter index complet, couche LLM, écriture MCP, ni export committé.
