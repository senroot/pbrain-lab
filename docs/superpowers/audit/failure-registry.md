# Registre des échecs de l'index — pbrain-lab

## Contexte

Ce registre recense les types d'échecs observés lors de l'audit de sessions (phase 0).
Il alimente le plan 3/3 (Banc d'évaluation C vs C+notes) en définissant les cas de test.

---

## Échecs identifiés

| ID | Type | Description | Fréquence | Sévérité |
|----|------|-------------|-----------|----------|
| E-001 | Ancre manquante | Note sans ancre dans le frontmatter YAML | 2/2 notes du corpus | Élevée |
| E-002 | Hash d'ancre obsolète | Hash BLAKE3 ne correspond plus au fichier ancré | 0 (détecté par doctor) | Moyenne |
| E-003 | Proposal périmée | Proposal > 30 jours dans `notes/proposals/` | 24 proposals orphelines | Faible |
| E-004 | AGENTS.md masqué | CLAUDE.md présent qui écrase AGENTS.md | 1 cas (ce dépôt) | Moyenne |
| E-005 | Ancre hors racine | Chemin d'ancre pointant hors de `repo_root` | 0 (bloqué par confinement) | Élevée (préventif) |

---

## Détails

### E-001 — Ancre manquante

Les 2 notes du corpus (`notes/corpus.md`, `notes/decision-d20-scope.md`) ont des ancres, mais c'est une exigence du schéma D21. Les notes de test dans `tests/fixture_repo/notes/` ont toutes des ancres valides.

### E-003 — Propositions orphelines

24 fichiers `gotcha-*.md` dans `tests/fixture_repo/notes/proposals/` sont générés par les tests et jamais nettoyés. Ils sont ignorés par `.gitignore` (règle M3, commit `626f36f`).

### E-004 — AGENTS.md masqué

Ce dépôt a un `CLAUDE.md` à la racine qui peut masquer `AGENTS.md`. Le module `doctor` détecte ce cas avec le code `AgentsMasked`.

---

## Prévention

Tous ces échecs sont détectés par `pbrain doctor` avec les codes de sortie appropriés :
- `AnchorMissing` → E-001, E-002
- `StaleProposal` → E-003
- `AgentsMasked` → E-004
- `AnchorChanged` (confinement) → E-005