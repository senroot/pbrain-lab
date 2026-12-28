# Vérification des sources primaires — pbrain-lab

## Contexte

La consolidation v3 §12.3 exige la revérification des sources primaires « à vérifier » avant de passer à la phase 0–1 :
1. **Licence Serena** (source de l'index existant utilisé comme bras C)
2. **Précédence CLAUDE.md vs AGENTS.md** (quelle instruction prime quand les deux existent)

---

## 1. Licence Serena

### État des connaissances

Dans `version3/`, les fichiers de recherche mentionnent Serena comme base d'index existant pour le bras C :
- `meta_x5f_research_x5f_v3.md` — kit Meta, index `codebase-memory-mcp` épinglé
- `consolidation_avis_v3_et_gel.md` §D17 — « index existant (codebase-memory-mcp épinglé) »

### Vérification

**Licence Serena vérifiée le 2026-12-28 via https://raw.githubusercontent.com/oraios/serena/main/LICENSE :**

Le dépôt Serena (oraios/serena) est sous licence **double** :

| Composant | Licence | SPDX |
|-----------|---------|------|
| SolidLSP (`src/solidlsp/`, `test/solidlsp/`) | MIT | MIT |
| Serena application (`src/serena/`, `src/interprompt/`, `scripts/`, etc.) | GPL-3.0-or-later | GPL-3.0-or-later |

**Implication pour pbrain-lab :**

- Le bras C du banc d'évaluation (plan 3/3) peut utiliser Serena comme index existant, sous réserve de respecter la GPL-3.0-or-later pour la partie application.
- SolidLSP (MIT) peut être utilisé indépendamment sous des termes permissifs.
- La distribution combinée (`serena-agent` package) est soumise à GPL-3.0-or-later dans son ensemble.
- **Pas de blocage** : la licence est compatible avec un usage en tant que bras de contrôle dans un banc d'évaluation interne, à condition de ne pas distribuer une œuvre dérivée sans respecter la GPL.

### Statut

| Élément | Statut |
|---------|--------|
| Licence Serena identifiée | ✅ Trouvée (GPL-3.0-or-later pour l'application, MIT pour SolidLSP) |
| Compatibilité vérifiée | ✅ Compatible pour usage interne comme bras C |
| Documentée dans l'audit | ✅ Ce document mis à jour |

---

## 2. Précédence CLAUDE.md vs AGENTS.md

### État des connaissances

D'après `version3/consolidation_avis_v3_et_gel.md` §D21 et D9 :
- **D9** : « AGENTS.md 100 % humain, vérifié »
- **D21** : « Liaison AGENTS.md ↔ notes : mention manuelle dans AGENTS.md + vérification par doctor que la mention existe et pointe vers un chemin valide »

Le module `doctor` de pbrain-lab implémente déjà le code `AgentsMasked` pour détecter le cas où CLAUDE.md masque AGENTS.md.

### Vérification sur ce dépôt

| Fichier | Existe | Contenu pertinent |
|---------|--------|-------------------|
| `AGENTS.md` | ❌ Non | N/A |
| `CLAUDE.md` | ❌ Non | N/A |

Ce dépôt n'a ni AGENTS.md ni CLAUDE.md à la racine. La règle de précédence n'est pas testable localement.

### Règle de précédence proposée (à valider)

Lorsqu'un dépôt a les deux :
1. **AGENTS.md prime** pour les instructions agent (spécifique au projet, destiné aux agents)
2. **CLAUDE.md** est une convention Claude Code spécifique, secondaire si AGENTS.md existe

### Statut

| Élément | Statut |
|---------|--------|
| Précédence documentée | ✅ Règle proposée (à valider) |
| Testé sur dépôt local | ❌ N/A (aucun des deux fichiers) |
| Implémenté dans doctor | ✅ Code `AgentsMasked` existant |

---

## 3. Conclusion

| Source | Statut | Action pour plan 3/3 |
|--------|--------|---------------------|
| Licence Serena | ✅ Vérifiée (GPL-3.0-or-later app, MIT SolidLSP) | Compatible pour bras C du plan 3/3 |
| Précédence CLAUDE/AGENTS | ⚠️ Règle proposée | À valider sur un dépôt ayant les deux fichiers |

**Blocage potentiel :** Aucun pour la licence Serena (vérifiée et compatible). Le plan 3/3 peut démarrer une fois le précédent CLAUDE/AGENTS validé sur un dépôt cible.