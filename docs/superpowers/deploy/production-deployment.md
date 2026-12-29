# Déploiement en production du shim pbrain

> **Contexte :** Suite au verdict GO du plan 3/3 (banc d'évaluation C vs C+notes, +16.25% de gain), le shim pbrain est déployé en production sur les dépôts cibles validés (topcoat et serena).
>
> **Verdict de référence :** `pilot-bench/verdict_v3.md` — GO (commit `2311117`)

---

## 1. Dépôts cibles

| Dépôt | Langage | Localisation | Configuration pbrain |
|-------|---------|--------------|---------------------|
| topcoat | Rust | `/home/senroot/Documents/RUST/topcoat` | `project.toml` + `notes/` |
| serena | TypeScript | `/home/senroot/Documents/RUST/serena` | `project.toml` + `notes/` |

---

## 2. Fichiers de configuration par dépôt

### `project.toml` (à la racine de chaque dépôt)

```toml
[capture]
enabled = true

[pbrain]
shim_version = "0.1.0"
notes_dir = "notes"
default_budget_bytes = 8192
```

### Dossier `notes/` (à la racine de chaque dépôt)

Structure :
```
notes/
├── proposals/      # Propositions en attente de promotion (D23)
├── decisions/      # Décisions ancrées
├── conventions/    # Conventions d'agent et de code
├── gotchas/        # Pièges connus et contournements
├── recipes/        # Recettes d'implémentation
├── invariants/     # Invariantes à préserver
├── boundaries/     # Frontières de module
└── commands/       # Commandes récurrentes
```

Chaque note contient un frontmatter YAML avec :
- `id`, `type`, `status`, `created`, `owner`
- `anchors` (référence au fichier/symbole ancré + hash BLAKE3)
- `derived_from` (commit + PR d'origine)
- `check` (kind: manual_review)

---

## 3. Utilisation du shim pbrain

### Compilation

```bash
cd /home/senroot/Documents/RUST/brain-research/pbrain-lab
cargo build --release
```

### Commandes disponibles

| Commande | Description |
|----------|-------------|
| `pbrain notes validate --root <repo> --notes <notes> --json` | Valide toutes les notes d'un dossier |
| `pbrain notes search --root <repo> --notes <notes> --paths <paths> --symbol <symbol>` | Recherche du savoir ancré (enveloppe §5.11) |
| `pbrain doctor --root <repo> --notes <notes> --json` | Diagnostic du dépôt (ancres, reviews, proposals périmées) |
| `pbrain capture --root <repo> --type <type> --anchor <anchor> --body <body>` | Capture une proposition (si `capture.enabled = true`) |
| `pbrain promote --root <repo> <proposal>` | Promeut une proposal en note active |
| `pbrain mcp --root <repo> --notes <notes>` | Démarre le serveur MCP stdio (outil `search_evidence`) |

### Exemple d'utilisation (search)

```bash
pbrain notes search \
  --root /home/senroot/Documents/RUST/topcoat \
  --notes /home/senroot/Documents/RUST/topcoat/notes \
  --paths crates/topcoat-core/macro \
  --symbol pretty \
  --json
```

---

## 4. Intégration MCP

Le shim expose un seul outil MCP `search_evidence` (lecture seule, D22) via transport stdio :

```json
{
  "name": "search_evidence",
  "description": "Retrieve anchored, re-verified project knowledge with a freshness proof.",
  "inputSchema": {
    "type": "object",
    "properties": {
      "query": { "type": "string" },
      "paths": { "type": "array", "items": { "type": "string" } },
      "budget_bytes": { "type": "integer" }
    },
    "required": ["query"]
  }
}
```

### Configuration d'un agent (exemple)

Ajouter dans la configuration de l'agent :
```json
{
  "mcpServers": {
    "pbrain": {
      "command": "/home/senroot/Documents/RUST/brain-research/pbrain-lab/target/release/pbrain",
      "args": ["mcp", "--root", "/home/senroot/Documents/RUST/topcoat", "--notes", "/home/senroot/Documents/RUST/topcoat/notes"]
    }
  }
}
```

---

## 5. Codes de sortie

| Code | Signification |
|------|---------------|
| 0 | OK — opération réussie |
| 1 | Findings bloquants (doctor / notes invalides / anchor_missing) |
| 2 | Erreur d'usage ou système |

---

## 6. Maintenance

### Validation régulière

Exécuter périodiquement `pbrain doctor` pour détecter :
- Ancres cassées (hash obsolète)
- Reviews dépassées
- Propositions périmées
- Agents masqués (AGENTS.md/CLAUDE.md absents)

### Mise à jour des notes

Lorsqu'un fichier ancré est modifié :
1. Recalculer le hash BLAKE3 de l'ancre
2. Mettre à jour le frontmatter de la note
3. Exécuter `pbrain notes validate` pour vérifier la cohérence

---

## 7. Références

| Fichier | Contenu |
|---------|---------|
| `pilot-bench/verdict_v3.md` | Verdict D18 GO |
| `pilot-bench/analysis_v3.md` | Analyse détaillée (504 runs) |
| `pilot-bench/runner.yaml` | Configuration du banc d'évaluation |
| `prereg/phase1.md` §11 | Résultats et verdict du banc |
| `src/shim.rs` | Cœur MCP `search_evidence` (lecture seule) |
| `src/main.rs` | CLI pbrain (Tâche 8) |
