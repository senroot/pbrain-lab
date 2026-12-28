---
id: "corpus-0-incrément-0"
type: "recipe"
status: "active"
created: "2026-12-28"
scope:
  paths:
    - "notes"
anchors:
  - anchor_kind: "file"
    ref: "notes/decision-d20-scope.md"
    normalizer: "norm-v0"
    on_change: "request_review"
    hash: "blake3:345f4ddd86b6bd7160bf7f2f52a1d46f35611f0bdc5f83c4132ac43518b8134f"
owner: "senroot"
check:
  kind: "manual_review"
---

# Corpus de notes — incrément 0

## Objectif

Ce corpus documente l'état actuel du projet pbrain-lab (incrément 0) pour
permettrice :
1. La **ré-ancrage** des décisions via hash BLAKE3 (hash du commit `a38e6ae`)
2. Le **gel** du périmètre (D20) avant tirage aléatoire des tâches (D19)
3. La **traçabilité** complète de ce qui a été validé / exclu / inclus

## Structure du corpus

Chaque entrée suit le format `notes/<type>-<id>.md` avec métadonnées YAML frontmatter.

### Décisions actives (gelées)

- **D01** : Architecture projet — thèse à prouver/réfuter (notes ancrées vs moteur de faits)
- **D02** : Protocole de validation — 6 relecteurs, verdict 6/6 valide
- **D17** : Canal livraison — `capture` → `proposals/` → promotion manuelle git
- **D18** : Règle ternaire GO/INCONCLUSIF/NO-GO + amortissement 60€/h horizon 10/50/200
- **D19** : Anti-fuite + stratification κ ≥ 0,7 couverture ≥ 60%
- **D20** : Gel périmètre — exclusions (SQLite, tree-sitter LLM, écriture MCP, export, réseau, identité symbole, contrats inter-langages)
- **D21** : Contrats note-v0.1 — enums gelés (type=gotcha, status=needs_review, anchor_kind fermé, check.kind statique, on_change=request_review, 8 valeurs status, hash blake3 complet, parseur tree-sitter)
- **D22** : Surface MCP lecture seule — `search_evidence` seul outil MCP écriture
- **D23** : Sécurité écriture — scan secrets, garde-fou promote
- **D24** : Budget pilote — 96 runs plafond 60 h-personnes

### Invariants §5.7 (proptest, complétés)

- **I1** : Ancre inconnue → `Missing`
- **I2** : Confinement `..` → `Missing`
- **I3** : Secret détecté → `SecretDetected`
- **I4** : Inconnus jamais vides
- **I5** : Note hors périmètre absente
- **I6** : Notes conflict servies avec `status=conflict`

### Notes clés (références)

- `notes/decision-d20-scope.md` — gel de périmètre D20 (voir ci-dessus)
- `notes/decision-auth-atomicity.md` — décision atomicité refresh auth (id: decision-auth-atomicity)
- `tests/fixture_repo/notes/decision-auth.md` — fixture décision auth
- `contracts/note.schema.json` — schéma note-v0.1 (D21)
- `src/mcp_stdio.rs` — transport stdio minimal MCP
- `src/main.rs` — CLI avec commande `Mcp`

### Exclusions definitives (hors périmètre incrément 0)

- ❌ SQLite — pas de BDD persistante
- ❌ Tree-sitter index complet — seul parseur normalisation
- ❌ Couche LLM — aucune génération/ compréhension modèle
- ❌ Écriture MCP — via CLI uniquement (`capture` → `proposals/`)
- ❌ Export committé — pas d'export auto git
- ❌ Réseau / télémétrie — aucune communication externe
- ❌ Identité persistante symboles — hypothesis (pas tracking)
- ❌ Contrats inter-langages (`serves`/`consumes`) — H4 hors MVP

### Inclusions definitives (dans périmètre incrément 0)

- ✅ Validation notes ancrées (schéma `note-v0.1`, enums gelés D21)
- ✅ Ré-ancrage 3 étages (file, signature, body_normalized) hash BLAKE3
- ✅ `doctor` — vérification ancres, revue en retard, propositions en attente
- ✅ Shim MCP lecture seule (`search_evidence`)
- ✅ Chemin écriture durci (`capture` → `proposals/`, scan secrets, promotion git manuelle)

## Hash de gel

Le corpus est gelé par le hash BLAKE3 du commit `a38e6ae` :
```
blake3:df4f8746ce2a24115307cf0e449e8166432546b855ae22b09b8a2a7983157777
```

Ce hash figure dans :
- `notes/ corpus.md` (cet ancrage)
- `prereg/phase1.md` section 10 (signatures opérateur + relecteur)
- `notes/decision-d20-scope.md` (référence D20)

## Signataires

- **Opérateur** : Amadou Diawara (username `senroot`)
- **Relecteur indépendant** : Claude (assistant IA)

## Prochaines étapes (après gel)

1. **Tirer les tâches** à graine aléatoire pré-enregistrée (D19) — 24 tâches × 2 dépôts × 2 répétitions = 96 runs
2. **Signer** `prereg/phase1.md` avec corpus + graine + hash
3. **Lancer le pilote** (96 runs, suivre métriques)
4. **Analyser résultats** → prouver ou réfuter thèse principale

## Métriques à suivre pendant pilote

- Taux de réussite par tâche
- Taux d'ancre `Missing` / `SecretDetected` / `conflict`
- Temps par run
- Taux de fuite (si observations inattendues)