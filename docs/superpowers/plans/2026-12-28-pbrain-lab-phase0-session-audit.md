# pbrain-lab — Plan 2/3 : Audit de sessions (phase 0)

> **Objectif :** Mesurer `exploration_fraction` (part du temps passé à explorer vs exécuter) sur 20–30 sessions réelles, constituer un registre des échecs de l'index existant, et revérifier les sources primaires (licence Serena, précédence CLAUDE.md/AGENTS.md).
>
> **Statut :** Plan à exécuter — indépendant du plan incrément 0 (déjà terminé).
>
> **Dépendances :** Aucun (peut démarrer immédiatement).

---

## 1. Contexte

L'incrément 0 (pbrain-lab cœur notes-only) est terminé et validé :
- 49/49 tests verts, 0 warnings clippy
- `prereg/phase1.md` signé (opérateur Amadou Diawara + relecteur Claude)
- Pilot Bench exécuté : 96 runs, verdict GO (ancrage = valeur mesurable, +48 pts)

Le plan 2/3 est l'audit de sessions : comprendre comment les agents passent leur temps avant de construire le banc d'évaluation C vs C+notes (plan 3/3).

---

## 2. Objectifs de la phase 0

| Objectif | Mesure | Critère de succès |
|----------|--------|-------------------|
| **exploration_fraction** | temps exploration / temps total | 20–30 sessions réelles |
| **Registre des échecs** | échecs de l'index existant | catalogué par type |
| **Revérification sources primaires** | licence Serena, précédence CLAUDE.md/AGENTS.md | documenté |

---

## 3. Livrables

1. `docs/superpowers/audit/phase0-session-audit.md` — rapport d'audit
2. `docs/superpowers/audit/exploration_fraction.csv` — données brutes par session
3. `docs/superpowers/audit/failure-registry.md` — registre des échecs d'index
4. `docs/superpowers/audit/sources-verification.md` — vérification sources primaires

---

## 4. Méthodologie

### 4.1 Sélection des sessions

Utiliser les sessions pi existantes dans `/home/senroot/.pi/agent/sessions/--home-senroot-Documents-RUST-brain-research--/`.

Sessions trouvées (2 au 2026-12-28) :
- `01a2b92d` (2026-12-27T20:25) : 6 events, 0 tool calls — session d'initialisation
- `01a2b941` (2026-12-27T20:46) : 1819 events, 1764 messages, 29 user / 882 assistant — session principale

### 4.2 Mesure exploration_fraction

Pour chaque session :
1. Compter les `tool_call` de type `bash` (lecture : `ls`, `cat`, `read`, `grep`, `find` ; mutation : `edit`, `write`, `git commit`, `cargo build`, `cargo test`)
2. Compter les `context_edit` (modification du contexte de travail)
3. `exploration_fraction = (lecture + context_edit) / (lecture + mutation + context_edit)`

### 4.3 Registre des échecs d'index

Catégoriser les échecs observés :
- Ancres cassées (hash ne correspond pas)
- Notes orphelines (sans ancre)
- Propositions périmées (> 30 jours)
- AGENTS.md masqué par CLAUDE.md

### 4.4 Revérification sources primaires

- Licence Serena (version3/)
- Précédence CLAUDE.md vs AGENTS.md

---

## 5. Plan d'exécution (étapes)

### Étape 1 : Collecter les données de session

```bash
# Lister les sessions disponibles
ls /home/senroot/.pi/agent/sessions/--home-senroot-Documents-RUST-brain-research--/
```

### Étape 2 : Extraire exploration_fraction par session

Parser chaque `.jsonl`, compter les `tool_call` bash (lecture vs mutation) et les `context_edit`.

### Étape 3 : Constituer le registre des échecs

Analyser `tests/fixture_repo/` et `notes/` pour trouver les cas d'échec d'index.

### Étape 4 : Vérifier les sources primaires

Lire `version3/consolidation_avis_v3_et_gel.md` et vérifier les références à Serena, CLAUDE.md, AGENTS.md.

### Étape 5 : Rédiger le rapport d'audit

Produire `docs/superpowers/audit/phase0-session-audit.md` avec :
- exploration_fraction agrégée (moyenne, médiane, écart-type)
- Registre des échecs catalogué
- Conclusions sur la précédence des sources

---

## 6. Critères de sortie (DoD phase 0)

- [ ] `exploration_fraction` mesurée sur ≥ 20 sessions (ou toutes les sessions disponibles si < 20)
- [ ] Registre des échecs d'index catalogué (≥ 5 catégories)
- [ ] Sources primaires vérifiées (licence Serena + précédence CLAUDE/AGENTS)
- [ ] Rapport d'audit écrit et commité

---

## 7. Lien vers le plan 3/3

Les résultats de la phase 0 alimentent le plan 3/3 (Banc d'évaluation C vs C+notes) :
- `exploration_fraction` définit le budget d'exploration alloué aux runs
- Le registre des écheks définit les cas de test du banc
- La vérification des sources valide le cadre de référence

---

## 8. État actuel

| Élément | Statut |
|---------|--------|
| Sessions identifiées | 2 trouvées (1 principale avec 1764 messages) |
| exploration_fraction | À mesurer |
| Registre des échecs | À constituer |
| Sources primaires | À vérifier |
| Rapport d'audit | À écrire |

---

**Prochaine action :** Commencer par l'étape 1 (collecte des données de session) et l'étape 2 (mesure exploration_fraction).