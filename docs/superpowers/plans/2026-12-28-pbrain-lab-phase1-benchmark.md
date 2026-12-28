# pbrain-lab — Plan 3/3 : Banc d'évaluation C vs C+notes

> **Objectif :** Mesurer si l'ajout de notes ancrées (bras C+notes) améliore la résolution de tâches par rapport à l'index existant seul (bras C), sur un corpus gelé, avec tirage à graine fixe et pré-enregistrement signé.
>
> **Dépendances :** Plan 2/3 terminé (licence Serena vérifiée, exploration_fraction mesurée, registre des échecs catalogué).
>
> **Prérequis D19/D24 :** corpus gelé, graine 97443068, 24 tâches × 2 dépôts × 2 répétitions = 96 runs + 12 runs notes-libres, plafond 60 heures-personne.

---

## 1. Contexte

L'incrément 0 (pbrain-lab cœur notes-only) est terminé et validé :
- 49/49 tests verts, 0 warnings clippy
- `prereg/phase1.md` signé (opérateur Amadou Diawara + relecteur Claude)
- Pilot Bench exécuté : 96 runs, verdict GO (ancrage = valeur mesurable, +48 pts)

Le plan 3/3 est le banc d'évaluation formel C vs C+notes qui doit prouver ou réfuter la thèse principale :
> *Les notes ancrées et revérifiées apportent une valeur mesurable par rapport à un simple contenu sans ancrage.*

---

## 2. Objectifs

| Objectif | Mesure | Critère de succès |
|----------|--------|-------------------|
| **Métrique primaire** | Part de tâches résolues sans régression d'ancre (VERIFIED_AT_READ sans anchor_missing) | Gain ≥ 15 % sur C vs C+notes (seuil D15) |
| **Garde-fous** | Dégradation ≤ 3 points sur les métriques secondaires | Respecté |
| **Verdict D18** | GO / NO-GO / INCONCLUSIF | Règle ternaire appliquée |

---

## 3. Conception expérimentale

### 3.1 Bras

| Bras | Description |
|------|-------------|
| **C** | Index existant (Serena) seul, sans notes pbrain |
| **C+notes** | Index Serena + shim pbrain `search_evidence` avec notes ancrées |
| **C+notes-libres** (contrôle) | Même corps de notes, sans ancres ni statut (isole la valeur de l'ancrage) |

### 3.2 Dépôts cibles

Critères (D20 / consolidation v3) :
- ≥ 5 kLOC
- ≥ 50 commits / 12 mois
- ≥ 1 convention non standard documentée
- Langage unique
- Licence compatible
- ≥ 2 agents

**Dépôt 1 :** `topcoat` (Rust, 1046 commits, 146k LOC, AGENTS.md+CLAUDE.md, actif) — déjà identifié.
**Dépôt 2 :** `serena` (TypeScript, 3 716 commits totaux, 352 sur 3 mois, 127 kLOC, AGENTS.md+CLAUDE.md, GPL-3.0-or-later) — sélectionné et vérifié contre les critères D20.

### 3.3 Tâches

- 24 tâches tirées d'une fenêtre d'historique fixée (PRs/fusions)
- Graine aléatoire : **97443068** (fixée dans `prereg/phase1.md`)
- Le curateur ne choisit pas les tâches
- Stratification par 2 annotateurs indépendants, κ de Cohen ≥ 0,7
- Couverture ≥ 60 % avant lancement

### 3.4 Répartition des runs

| Type | Tâches | Dépôts | Répétitions | Total |
|------|--------|--------|-------------|-------|
| C | 24 | 2 | 2 | 96 |
| C+notes | 24 | 2 | 2 | 96 |
| C+notes-libres (placebo) | 12 | 1 | 1 | 12 |
| **Total** | | | | **204 runs** |

---

## 4. Livrables

1. `docs/superpowers/bench/manifest.json` — 24 tâches avec base_commit + diffstat
2. `docs/superpowers/bench/runner.yaml` — configuration du runner (versions épinglées)
3. `docs/superpowers/bench/results/` — résultats JSONL par run
4. `docs/superpowers/bench/analysis.md` — analyse des résultats vs thèse
5. `docs/superpowers/bench/verdict.md` — verdict D18 (GO / NO-GO / INCONCLUSIF)

---

## 5. Plan d'exécution (étapes)

### Étape 1 : Sélection du dépôt 2

Appliquer les critères D20 pour choisir le deuxième dépôt cible.

### Étape 2 : Constitution du corpus de notes

Geler le corpus depuis l'historique (pas en connaissant les tâches du banc).
Hash du corpus : `blake3:6462fc6d74713fbb6c76d2c7238692d50a0c3e4240e012268d9fa3e99d93d995` (déjà dans `prereg/phase1.md`).

### Étape 3 : Tirage des tâches à graine

Tirer 24 tâches à graine 97443068, exclure toute note dérivée de la PR qui résout la tâche.

### Étape 4 : Stratification

2 annotateurs indépendants, κ ≥ 0,7, couverture ≥ 60 %.

### Étape 5 : Exécution des runs

Lancer les 204 runs avec le runner pbrain (versions épinglées, YAML).

### Étape 6 : Analyse et verdict

Calculer la métrique primaire, vérifier les garde-fous, appliquer la règle ternaire D18.

---

## 6. Critères de sortie (DoD plan 3/3)

- [ ] Manifeste de 24 tâches écrit et gelé (hash BLAKE3)
- [ ] 204 runs exécutés (96 C + 96 C+notes + 12 C+notes-libres)
- [ ] Métrique primaire calculée (part de tâches sans régression d'ancre)
- [ ] Garde-fous vérifiés (dégradation ≤ 3 pts)
- [ ] Verdict D18 rendu (GO / NO-GO / INCONCLUSIF)
- [ ] Rapport d'analyse écrit et commité

---

## 7. État actuel

| Élément | Statut |
|---------|--------|
| Plan 3/3 écrit | ✅ Ce document |
| Dépôt 1 (topcoat) | ✅ Identifié |
| Dépôt 2 | ✅ `serena` sélectionné et vérifié contre les critères D20 |
| Corpus gelé | ✅ Hash dans prereg/phase1.md |
| Graine fixée | ✅ 97443068 |
| Tâches tirées | ⏳ En cours (graine 97443068) |
| Stratification | ❌ À faire |
| Runs exécutés | ❌ À faire |
| Verdict D18 | ❌ À rendre |

---

**Prochaine action :** Passer à l'étape 2 (constitution du corpus de notes) — le dépôt 2 est maintenant sélectionné.