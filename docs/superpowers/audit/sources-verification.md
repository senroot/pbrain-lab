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

À ce jour, **aucune licence Serena n'a été trouvée** sur le poste. Le bras C du pilot bench (exécuté) n'a pas utilisé Serena directement — il a utilisé `pbrain notes search` sur les notes du dépôt pbrain-lab lui-même.

### Action requise

Avant le plan 3/3 (banc C vs C+notes complet avec Serena comme bras C) :
- [ ] Localiser le dépôt Serena / codebase-memory-mcp
- [ ] Vérifier sa licence (compatibilité avec l'usage en tant que bras de contrôle)
- [ ] Documenter la licence et ses contraintes dans ce fichier

### Statut

| Élément | Statut |
|---------|--------|
| Licence Serena identifiée | ❌ Non trouvée |
| Compatibilité vérifiée | ❌ En attente |
| Documentée dans l'audit | ❌ En attente |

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
| Licence Serena | ❌ Non trouvée | À localiser et vérifier avant d'utiliser Serena comme bras C |
| Précédence CLAUDE/AGENTS | ⚠️ Règle proposée | À valider sur un dépôt ayant les deux fichiers |

**Blocage potentiel :** sans la licence Serena, le bras C complet (Serena + pbrain shim) ne peut pas être configuré pour le plan 3/3.