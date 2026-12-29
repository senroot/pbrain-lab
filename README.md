# pbrain-lab

**Mémoire de travail persistante pour agents de code** — conserver l'intention utilisateur, les décisions et l'état d'avancement au-delà d'un changement de modèle ou d'un compactage de contexte. Les instructions de projet rappellent à l'agent de charger et maintenir cette mémoire; MCP et le CLI fournissent le rappel et le cycle de proposition/approbation.

## Objectif du projet

### But principal

Un agent frais doit pouvoir retrouver rapidement l'objectif défini par l'utilisateur, ses contraintes, les décisions confirmées, l'état du travail et la prochaine action — sans relire toute la conversation ni confondre une tâche secondaire avec le but principal.

La mémoire durable est lisible et versionnée dans le dépôt. Elle ne contient pas de transcript brut ni de secrets. L'agent propose une mise à jour et l'utilisateur l'approuve avant qu'elle remplace la mémoire active. Les notes ancrées existantes restent disponibles pour le savoir de projet et la recherche d'évidence.

MCP ne sait pas détecter universellement le pourcentage de contexte restant ou un compactage. Le chemin portable repose donc sur les instructions `PBRAIN.md` et le rappel explicite au démarrage/reprise; les hooks propres à un CLI sont facultatifs.

## Architecture

### Contrats (source de vérité, language-neutral)

- **`contracts/note.schema.json`** : schéma de note `note-v0.1` (enums gelés D21)
  - `type` : `decision | convention | invariant | gotcha | recipe | boundary | command`
  - `status` : `active | needs_review | conflict | superseded | archived`
  - `anchor_kind` : `file | signature | body_normalized` (enum fermé)
  - `check.kind` : statique uniquement (`test_exists | symbol_exists | import_forbidden | dependency_rule | manifest_entry | manual_review`)
  - `on_change` : `inform | request_review | block_ci | withdraw`

- **`contracts/response.schema.json`** : enveloppe de réponse `response-v0.1`
  - Champs requis : `contract_version, status, verified_at, query, results, omitted_results, unknowns, next_actions`
  - `status` enum : `VERIFIED_AT_READ | SNAPSHOT_CHANGED | STALE | PARTIAL | INDEXING | ERROR | NOT_FOUND | AMBIGUOUS`

- **`contracts/memory.schema.json`** : mémoire durable `pbrain-memory-v1`
  - Objectif, critères de réussite, contraintes, décisions, état courant, progrès, prochaines étapes et questions ouvertes.
  - Les entrées portent un statut (`confirmed`, `hypothesis`, `proposed`), une source et une date.
  - Propositions séparées de la mémoire active; une approbation explicite est requise pour appliquer.

- **`contracts/anchors-norm-v0.md`** : spec de normalisation `norm-v0`
  - `file` : BLAKE3 des octets bruts
  - `signature` : nœud tree-sitter → span → NFC → espaces réduits → strip → BLAKE3
  - `body_normalized` : nœud complet → commentaires retirés → NFC → espaces réduits → BLAKE3

### Modules Rust

```
src/
├── lib.rs           # Exposition des modules publics
├── main.rs          # CLI (clap) + point d'entrée binaire
├── notes.rs         # Modèle de note + validation de schéma
├── anchors.rs       # Résolution d'ancres + hash BLAKE3
├── search.rs        # Recherche + enveloppe response-v0.1
├── doctor.rs        # Vérification des ancres + revue en retard
├── capture.rs       # Chemin d'écriture durci (proposals/)
├── memory.rs        # Mémoire durable, rappel compact et workflow de propositions
├── secrets.rs       # Scan secrets (openai, aws, github, jwt, private_key)
├── norm.rs          # Normalisation tree-sitter (signature/body)
├── shim.rs          # Cœur MCP pur (McpServer, call_tool, tool_schema)
└── mcp_stdio.rs     # Transport stdio JSON-RPC 2.0 (Ruling Z)
```

### CLI `pbrain`

```sh
# Valider une note
pbrain notes validate --root <repo> --notes <dossier_notes> [--json]

# Rechercher dans les notes ancrées
pbrain notes search --root <repo> --notes <dossier_notes> \
  [--paths src/auth,src/api] [--symbol authenticate] [--budget 8192] [--json]

# Diagnostic (ancres, revue en retard, propositions)
pbrain doctor --root <repo> --notes <dossier_notes> [--json]

# Capturer une proposition (désactivé par défaut, D23)
pbrain capture --root <repo> --type <note_type> --anchor <ref> [--body <texte>] [--file <chemin>] [--json]

# Promouvoir une proposition (git mv manuel, D23)
pbrain promote --root <repo> --proposal <nom_fichier.json> [--json]

# Lancer le serveur MCP (stdio)
pbrain mcp --root <repo> --notes <dossier_notes>
```

**Codes de sortie** : `0` ok, `1` constats bloquants, `2` erreur d'usage ou E/S.

## Transport MCP (stdio)

Le binaire `pbrain` expose un serveur MCP (Model Context Protocol) via le transport **stdio** (JSON-RPC 2.0 par entrée/sortie standard). C'est le point d'entrée unique pour qu'un agent MCP consomme la base de connaissance.

### Lancer le serveur

```sh
pbrain mcp --root <racine_du_repo> --notes <dossier_notes>
```

Le serveur lit les requêtes JSON-RPC sur stdin et écrit les réponses sur stdout. Une seule ligne JSON par message (pas de couleur, pas de télémétrie).

### Outils exposés

- **`search_evidence`** : recherche dans les notes ancrées. Paramètres :
  - `query` (string) : requête de recherche
  - `paths` (optionnel, liste de chemins) : filtrer par chemins
  - `budget_bytes` (optionnel, défaut 8000) : budget de troncature

  Retourne l'enveloppe `response-v0.1` (voir `contracts/`).
- **`memory_recall`** : rappel compact des objectifs, contraintes, décisions et état (`budget_bytes` optionnel).
- **`memory_propose`** : valide et sauvegarde une proposition complète sans changer la mémoire active.
- **`memory_apply`** : applique une proposition uniquement après approbation utilisateur explicite; le CLI offre aussi `memory approve`.

### Initialiser et utiliser la mémoire

```sh
pbrain memory init --root .
# Créer/éditer un candidat séparé après clarification de l'intention utilisateur
cp memory/project.yaml /tmp/project-memory-proposed.yaml
# éditer /tmp/project-memory-proposed.yaml, sans modifier la mémoire active
pbrain memory validate --root .
pbrain memory recall --root . --budget 6000
pbrain memory propose --root . --file /tmp/project-memory-proposed.yaml
pbrain memory show-proposal --root . <proposal-id>
# Seulement après accord explicite de l'utilisateur :
pbrain memory approve --root . <proposal-id> --confirm
```

Chaque entrée documente sa provenance et son statut :

```yaml
objective:
  text: "Objectif confirmé par l'utilisateur"
  status: confirmed
  source: "user: demande explicite"
  updated_at: "2026-12-29"
```

Le guide portable d'intégration est [`PBRAIN.md`](PBRAIN.md). Configurez le CLI
pour le charger depuis ses instructions natives (par exemple `AGENTS.md`,
`CLAUDE.md` ou équivalent). Les hooks automatiques sont facultatifs.

### Implémentation

- **`src/mcp_stdio.rs`** : transport stdio minimal (JSON-RPC 2.0, méthodes `initialize`, `tools/list`, `tools/call`).
- **`src/shim.rs`** : cœur MCP pur (`McpServer`, `call_tool`, schéma d'outil), indépendant du transport.
- **`src/main.rs`** : sous-commande `mcp` qui câble le transport au cœur.

**Ruling Z** : `rmcp` 3.17.0 inapplicable (API async complexe) → JSON-RPC 2.0 stdio fait main. Cœur pur inchangé.

## Invariants §5.7 (fraîcheur)

Six invariants testés via proptest (`tests/test_invariants.rs`) :

1. **I1** : ancre inconnue → `Missing` (jamais servi silencieusement)
2. **I2** : confinement `..` → `Missing` (jamais hors racine)
3. **I3** : secret → `SecretDetected` (jamais persisté)
4. **I4** : `unknowns` jamais vide (honnêteté des preuves)
5. **I5** : note hors périmètre absente (confinement scope)
6. **I6** : notes `conflict` servies avec `status=conflict` (jamais masquées)

## Installation

```sh
# Prérequis : Rust ≥ 1.75, toolchain stable
cargo build --release

# Le binaire est dans target/release/pbrain
./target/release/pbrain --help
```

## Tests

```sh
# Lancer tous les tests
cargo test

# Tests d'invariants (proptest)
cargo test test_invariants

# Tests MCP (smoke test)
cargo test test_mcp_stdio
```

## État et limites

La mémoire durable et le rappel constituent le chemin de base; la compréhension
architecturale du code reste approfondie par `search_evidence` et la lecture
des fichiers cités. Le runner d'évaluation de `src/runner.rs` simule certains
résultats et ne démontre pas à lui seul une réduction réelle des tokens ou du
temps. Les résultats archivés dans `pilot-bench/` doivent être considérés
comme des artefacts de recherche, pas comme une preuve de l'efficacité de la
mémoire persistante.

## Références

- **Plan d'implémentation** : `docs/superpowers/plans/2026-12-25-pbrain-lab-core-rust.md`
- **Consolidation des avis v3** : `version3/consolidation_avis_v3_et_gel.md`
- **Recherche project brain v3** : `version3/recherche_project_brain_v3.md`
- **Décisions D17–D24** : consolidation §3 (conversion des P0 en décisions)

## Licence

MIT License — voir [`LICENSE`](LICENSE). Projet de recherche sous licence permissive pour favoriser la réutilisation et la contribution extérieure.