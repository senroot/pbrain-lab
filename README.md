# pbrain-lab

**Squelette Rust pour notes ancrées et revérifiées** — validation de notes ancrées, ré-ancrage 3 étages, `doctor`, shim MCP `search_evidence`, chemin d'écriture durci.

## Objectif du projet

### Thèse validée (6/6 relecteurs)

Le brain ne vend pas la compréhension du projet, mais le **savoir non dérivable du code** ancré + les faits recalculables servis avec preuve et fraîcheur.

### Ce que pbrain-lab prouve ou réfute

Ce squelette existe pour **prouver ou réfuter** qu'il vaut la peine de servir des notes ancrées et revérifiées, **avant tout moteur de faits** (gel D20).

- **Bras principal C+notes** : index existant + shim MCP stdio d'un seul outil `search_evidence` qui lit `notes/*.md`, vérifie les ancres à la lecture, et répond dans l'enveloppe §5.11.
- **Bras de contrôle C+notes-libres** : mêmes corps de notes, **sans ancres ni statut**, injectés en continu. Isole la valeur de l'**ancrage** de la valeur du simple contenu.
- **Règle de décision ternaire** : GO (≥ 15 % gain strate + ≥ 3 % global) / INCONCLUSIF / NO-GO (IC exclut gain 15 %).

### Périmètre (gel D20)

**Inclus dans l'incrément 0 :**
- Validation de notes ancrées (schéma `note-v0.1`, enums gelés D21)
- Ré-ancrage 3 étages (file, signature, body_normalized) avec hash BLAKE3
- `doctor` : vérification des ancres, revue en retard, propositions en attente
- Shim MCP lecture seule (`search_evidence`)
- Chemin d'écriture durci (`capture` → `proposals/`, scan secrets, promotion git manuelle)

**Exclus (déclencheurs de réexamen dans la consolidation D20) :**
- SQLite, tree-sitter index complet, couche LLM
- Écriture MCP (écriture = CLI uniquement)
- Export committé, réseau, télémétrie
- Identité persistante des symboles (régressée à hypothesis)
- Contrats inter-langages `serves`/`consumes` (hypothèse H4)

## Architecture

### Contrats (source de vérité, language-neutral)

- **`contracts/note.schema.json`** : schéma de note `note-v0.1` (enums gelés D21)
  - `type` : `decision | convention | invariant | gotcha | recipe | boundary | command`
  - `status` : `active | needs_review | conflict | superseded | archived`
  - `anchor_kind` : `file | signature | body_normalized` (enum fermé)
  - `check.kind` : statique uniquement (`test_exists | symbol_exists | import_forbidden | dependency_rule | manifest_entry | manual_review`)
  - `on_change` : `inform | request_review | block_ci | withdraw`

- **`contracts/response.schema.json`** : enveloppe de réponse `response-v0.1`
  - Champs requis : `snapshot_id, status, verified_at, coverage, unknowns, next_actions`
  - `status` enum : `VERIFIED_AT_READ | SNAPSHOT_CHANGED | STALE | PARTIAL | INDEXING | ERROR | NOT_FOUND | AMBIGUOUS`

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

### Outil exposé

- **`search_evidence`** : recherche dans les notes ancrées. Paramètres :
  - `query` (string) : requête de recherche
  - `paths` (optionnel, liste de chemins) : filtrer par chemins
  - `budget_bytes` (optionnel, défaut 8000) : budget de troncature

  Retourne l'enveloppe `response-v0.1` (voir `contracts/`).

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
# Lancer tous les tests (49 tests, 0 warning)
cargo test

# Tests d'invariants (proptest)
cargo test test_invariants

# Tests MCP (smoke test)
cargo test test_mcp_stdio
```

## État du projet

### Incrément 0 : complet ✅

- **9 tâches SDD** livrées (modèle de note, ancres, recherche, doctor, capture, secrets, norm, shim, invariants)
- **DoD item 4** : transport MCP stdio implémenté (Ruling Z)
- **49/49 tests verts**, 0 warning
- **Auto-revue** : verdict Approved (0 Critical, 0 Important, 2 Mined)

### Prochaines étapes

1. **Signer `prereg/phase1.md`** (opérateur + relecteur indépendant) avant run pilote
2. **Écrire le corpus de notes** depuis l'historique (pas en connaissant les tâches du banc)
3. **Geler le corpus** par hash de commit (chaque note porte `derived_from.commit`)
4. **Tirer les tâches** à graine aléatoire pré-enregistrée (D19)
5. **Lancer le pilote** : 24 tâches × 2 dépôts × 2 répétitions = 96 runs principaux (D24)

## Références

- **Plan d'implémentation** : `docs/superpowers/plans/2026-12-25-pbrain-lab-core-rust.md`
- **Consolidation des avis v3** : `version3/consolidation_avis_v3_et_gel.md`
- **Recherche project brain v3** : `version3/recherche_project_brain_v3.md`
- **Décisions D17–D24** : consolidation §3 (conversion des P0 en décisions)

## Licence

MIT License — voir [`LICENSE`](LICENSE). Projet de recherche sous licence permissive pour favoriser la réutilisation et la contribution extérieure.