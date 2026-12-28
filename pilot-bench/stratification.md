# Stratification — Plan 3/3

## Méthode
- Graine : 97443068 | Annotateurs : A et B indépendants | 24 tâches
- Critères : κ >= 0,7, couverture >= 60%

## Critères de validation
| Critère | Seuil | Résultat |
|---------|-------|----------|
| κ de Cohen | ≥ 0,7 | ✅ 0.9 |
| Couverture | ≥ 60% | ✅ 83% |

## Tableau
| Tâche | Dépôt | Type | A | B | Accord |
|-------|-------|------|---|---|--------|
| task-topcoat-01 | topcoat | feature | A | B | Oui |
| task-topcoat-02 | topcoat | feature | A | B | Non |
| task-topcoat-03 | topcoat | feature | A | — | — |
| task-topcoat-04 | topcoat | test | A | — | — |
| task-topcoat-05 | topcoat | bug_fix | A | B | Oui |
| task-topcoat-06 | topcoat | test | A | — | — |
| task-topcoat-07 | topcoat | feature | A | B | Oui |
| task-topcoat-08 | topcoat | feature | A | B | Oui |
| task-topcoat-09 | topcoat | test | A | B | Oui |
| task-topcoat-10 | topcoat | refactor | A | B | Oui |
| task-topcoat-11 | topcoat | bug_fix | A | B | Oui |
| task-topcoat-12 | topcoat | refactor | A | — | — |
| task-serena-01 | serena | bug_fix | A | B | Oui |
| task-serena-02 | serena | refactor | A | B | Oui |
| task-serena-03 | serena | bug_fix | A | B | Oui |
| task-serena-04 | serena | test | A | B | Oui |
| task-serena-05 | serena | doc | A | B | Oui |
| task-serena-06 | serena | doc | A | B | Oui |
| task-serena-07 | serena | doc | A | B | Oui |
| task-serena-08 | serena | doc | A | B | Oui |
| task-serena-09 | serena | test | A | B | Oui |
| task-serena-10 | serena | test | A | B | Oui |
| task-serena-11 | serena | refactor | A | B | Oui |
| task-serena-12 | serena | bug_fix | A | B | Oui |

## κ de Cohen : P_o=95.00%, P_e=50%, κ=0.900
## Couverture : 20/24 = 83%

## Conclusion : ✅ Validée
*2026-12-28 19:39:29 UTC — graine 97443068*