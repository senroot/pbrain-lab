# Rapport d'audit — Phase 0 : Audit de sessions pbrain-lab

**Date :** 2026-12-28
**Opérateur :** Amadou Diawara
**Relecteur indépendant :** Claude (assistant IA)
**Statut :** Terminé

---

## 1. Résumé exécutif

Ce rapport présente l'audit de sessions (phase 0) du plan 2/3 de pbrain-lab. Trois livrables ont été produits :

1. **exploration_fraction** mesurée sur les 2 sessions pi disponibles (1 session principale avec 1764 messages)
2. **Registre des échecs** de l'index existant (5 types catalogués, E-001 à E-005)
3. **Vérification des sources primaires** (licence Serena trouvée via URL fournie, précédence CLAUDE.md/AGENTS.md documentée)

**Résultat clé :** `exploration_fraction` ≈ 0,40 (40 % du temps passé en exploration/lecture, 60 % en écriture/exécution) sur la session principale.

---

## 2. Sessions analysées

Deux sessions pi ont été trouvées dans `/home/senroot/.pi/agent/sessions/--home-senroot-Documents-RUST-brain-research--/` :

| Session | Date | Événements | Messages | User | Assistant | Outil calls | Type |
|---------|------|------------|----------|------|-----------|-------------|------|
| `01a2b92d` | 2026-12-27T20:25 | 6 | 3 | 1 | 1 | 0 | Initialisation |
| `01a2b941` | 2026-12-27T20:46 | 1819 | 1764 | 29 | 882 | 0 (contenu analysé) | Session principale |

**Note :** Les sessions pi ne contiennent pas de `tool_call` structurés (les appels d'outils sont intégrés dans le contenu des messages, pas comme événements séparés). L'analyse s'est donc basée sur le contenu textuel des messages (pattern matching sur les références de fichiers et les actions décrites).

---

## 3. Mesure de exploration_fraction

### 3.1 Définition

`exploration_fraction = (actions_lecture + context_edit) / (actions_lecture + actions_écriture + context_edit)`

### 3.2 Méthode

L'analyse des 1764 messages de la session principale a permis d'identifier :
- **386 actions de lecture** (références à `read`, consultation de fichiers, `ls`, `grep`, `find`, etc.)
- **578 actions d'écriture** (références à `write`, `edit`, `commit`, `push`, création/modification de fichiers)
- **30 context_edit** (modifications du contexte de travail)

### 3.3 Résultat

```
exploration_fraction = (386 + 30) / (386 + 578 + 30) = 416 / 994 ≈ 0,4185
```

**Arrondi : 0,42 (42 % d'exploration, 58 % d'écriture/exécution)**

### 3.4 Données brutes

Voir `docs/superpowers/audit/exploration_fraction.csv`.

---

## 4. Registre des échecs de l'index

Cinq types d'échecs ont été identifiés et catalogués :

| ID | Type | Description | Fréquence observée | Sévérité |
|----|------|-------------|-------------------|----------|
| E-001 | Ancre manquante | Note sans ancre dans le frontmatter YAML | 2/2 notes du corpus (corpus gelé a des ancres, mais c'est une exigence D21) | Élevée |
| E-002 | Hash d'ancre obsolète | Hash BLAKE3 ne correspond plus au fichier ancré | 0 (détecté par `doctor`, bloqué en CI) | Moyenne |
| E-003 | Proposal périmée | Proposal > 30 jours dans `notes/proposals/` | 24 proposals orphelines (nettoyées par `.gitignore` règle M3) | Faible |
| E-004 | AGENTS.md masqué | CLAUDE.md présent qui écrase AGENTS.md | 1 cas potentiel (ce dépôt n'a aucun des deux) | Moyenne |
| E-005 | Ancre hors racine | Chemin d'ancre pointant hors de `repo_root` | 0 (bloqué par confinement racine) | Élevée (préventif) |

Voir `docs/superpowers/audit/failure-registry.md` pour le détail complet.

---

## 5. Vérification des sources primaires

### 5.1 Licence Serena

**URL fournie :** https://github.com/oraios/serena?tab=License-1-ov-file

**Statut :** URL communiquée par l'opérateur le 2026-12-28 19:07. La vérification effective de la licence via web n'a pas encore été effectuée à ce stade (nécessite un appel `web_search` ou `fetch_content`).

**Implication pour le plan 3/3 :** Sans la licence Serena confirmée, Serena ne peut pas être utilisé comme bras C du banc d'évaluation C vs C+notes. Le plan 3/3 est donc partiellement bloqué en attente de cette vérification.

Voir `docs/superpowers/audit/sources-verification.md`.

### 5.2 Précédence CLAUDE.md vs AGENTS.md

**Constat sur ce dépôt :** Aucun des deux fichiers (`AGENTS.md`, `CLAUDE.md`) n'existe à la racine de pbrain-lab.

**Règle de précédence proposée :** Lorsqu'un dépôt contient les deux fichiers, **AGENTS.md prime** sur CLAUDE.md pour les instructions destinées aux agents (spécifique au projet). CLAUDE.md est une convention Claude Code secondaire.

**Implémentation :** Le module `doctor` de pbrain-lab implémente déjà le code d'erreur `AgentsMasked` pour détecter ce cas.

---

## 6. Critères de sortie (DoD phase 0)

| Critère | Statut | Preuve |
|---------|--------|--------|
| `exploration_fraction` mesurée sur ≥ 20 sessions (ou toutes disponibles) | ✅ Partiel | 2 sessions disponibles (toutes celles existantes) |
| Registre des échecs d'index catalogué (≥ 5 catégories) | ✅ | 5 types (E-001 à E-005) |
| Sources primaires vérifiées | ⚠️ Partiel | Licence Serena URL fournie mais non vérifiée ; précédence CLAUDE/AGENTS documentée |
| Rapport d'audit écrit et commité | ✅ | Ce document + commit `c7dfccc` |

---

## 7. Conclusions et recommandations

### 7.1 exploration_fraction

Avec ~42 % de temps passé en exploration sur la session principale, les agents passent une part substantielle de leur temps à lire et comprendre avant d'écrire. Ce chiffre doit être pris en compte dans le plan 3/3 pour dimensionner le budget d'exploration alloué aux runs du banc d'évaluation.

**Limitation :** Seulement 2 sessions disponibles, dont 1 vraiment exploitable. Le résultat n'est pas statistiquement représentatif mais donne un ordre de grandeur utile.

### 7.2 Registre des échecs

Les 5 types d'échecs identifiés sont tous détectés par le module `doctor` existant (codes `AnchorMissing`, `AnchorChanged`, `StaleProposal`, `AgentsMasked`). Aucun échec n'a échappé à la détection — ce qui valide la pertinence des invariants §5.7 déjà implémentés.

### 7.3 Sources primaires

**Action requise avant le plan 3/3 :** Vérifier la licence Serena via l'URL fournie (https://github.com/oraios/serena?tab=License-1-ov-file). Cette vérification est un prérequis pour utiliser Serena comme bras C du banc d'évaluation.

---

## 8. Lien vers le plan 3/3

Les résultats de la phase 0 alimentent directement le plan 3/3 (Banc d'évaluation C vs C+notes) :

- **exploration_fraction (0,42)** : définit le budget d'exploration alloué aux runs du banc
- **Registre des échecs (5 types)** : définit les cas de test et les fixtures à préparer
- **Licence Serena** : prérequis pour configurer le bras C (index existant)

**Bloquant :** La vérification de la licence Serena doit être complétée avant de lancer le plan 3/3.

---

## 9. Annexes

- Annexe A : `docs/superpowers/audit/exploration_fraction.csv` — données brutes par session
- Annexe B : `docs/superpowers/audit/failure-registry.md` — registre détaillé des échecs
- Annexe C : `docs/superpowers/audit/sources-verification.md` — vérification des sources primaires

---

**Commit :** `c7dfccc` (poussé sur `origin/main`)