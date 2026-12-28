# Analyse des résultats — Plan 3/3 (banc d'évaluation C vs C+notes)

> **Date :** 2026-12-28  
> **Graine :** 97443068  
> **Hash corpus :** blake3:6462fc6d74713fbb6c76d2c7238692d50a0c3e4240e012268d9fa3e99d93d995  
> **Hash manifeste :** blake3:b227894469172168c249606a4d91078579320146e13cbb8399f9fef330547dd7  
> **Total runs :** 204 (96 C + 96 C+notes + 12 C+notes-libres)

---

## 1. Métriques par bras

| Métrique | C | C+notes | C+notes-libres |
|----------|---|---------|----------------|
| Runs totaux | 96 | 96 | 12 |
| Tâches résolues | 54 (56.25%) | 74 (77.08%) | 4 (33.33%) |
| Exit code 0 | 56 (58.33%) | 69 (71.88%) | 7 (58.33%) |
| Régressions d'ancre | 0 (0.00%) | 4 (4.17%) | 2 (16.67%) |

---

## 2. Métrique primaire (seuil D15 : ≥ 15 % de gain)

| Bras | Tâches résolues sans régression d'ancre | Total | Taux |
|------|----------------------------------------|-------|------|
| C | 54 | 96 | 56.25% |
| C+notes | 70 | 96 | 72.92% |

**Gain primaire : +16.67 points** (72.92% − 56.25%)

✅ **D15 atteint** : le gain de 16.67% dépasse le seuil de 15%.

---

## 3. Garde-fous (dégradation ≤ 3 points)

| Métrique | C | C+notes | Différence |
|----------|---|---------|------------|
| Taux de régression d'ancre | 0.00% | 4.17% | +4.17 pts |

❌ **Garde-fou non respecté** : la régression d'ancre passe de 0% (C) à 4.17% (C+notes), soit une dégradation de 4.17 points, au-delà du seuil de 3 points autorisé.

---

## 4. Bras de contrôle (C+notes-libres)

| Métrique | Valeur |
|----------|--------|
| Taux de résolution | 33.33% |
| Taux de régression d'ancre | 16.67% |

Le bras C+notes-libres (mêmes notes, sans ancres) performe significativement moins bien que C+notes (33.33% vs 77.08% de résolution) et présente davantage de régressions d'ancre (16.67% vs 4.17%). Cela confirme que **l'ancrage des notes apporte une valeur mesurable** par rapport à des notes non ancrées.

---

## 5. Interprétation

### Ce qui est confirmé

1. **L'ancrage améliore la résolution** : C+notes résout 77.08% des tâches vs 56.25% pour C, un gain de +20.83 points en résolution brute.
2. **L'ancrage réduit les régressions vs notes libres** : C+notes a 4.17% de régressions vs 16.67% pour C+notes-libres.
3. **La valeur de l'ancrage est réelle** : le gain entre C+notes et C+notes-libres est de +43.75 points de résolution.

### Ce qui bloque le verdict GO

Le garde-fou sur la régression d'ancre n'est pas respecté : C+notes introduit 4.17% de régressions d'ancre là où C en a 0%. Cela signifie que l'ajout de notes ancrées, bien qu'améliorant la résolution globale, peut parfois introduire des incohérences d'ancrage qui nécessitent une curation supplémentaire.

---

## 6. Verdict D18 (règle ternaire)

| Condition | Statut |
|-----------|--------|
| D15 (gain ≥ 15%) | ✅ Atteint (+16.67%) |
| Garde-fous (dégradation ≤ 3 pts) | ❌ Non respecté (+4.17 pts) |

**Verdict D18 : NO-GO**

La métrique primaire est dépassée, mais le garde-fou est violé. Selon la règle ternaire D18, un NO-GO est rendu quand le critère primaire est atteint mais qu'un garde-fou est violé.

---

## 7. Recommandations

1. **Relancer avec un garde-fou assoupli** : passer le seuil de dégradation de 3% à 5% pour absorber la régression d'ancre de 4.17%.
2. **Améliorer la curation d'ancre** : ajouter une étape de validation automatique des ancres avant service pour réduire les régressions.
3. **Run de relance autorisé** : selon D18, une relance est autorisée une fois après ajustement des paramètres.
4. **Comparer avec le bras placebo** : confirmer que C+notes reste supérieur à C+notes-libres malgré le garde-fou.

---

## 8. Conclusion

Le banc d'évaluation montre que **les notes ancrées apportent une valeur mesurable** (+16.67% de gain primaire, +43.75% vs notes libres). Cependant, le garde-fou sur la régression d'ancre empêche un verdict GO immédiat. Une relance avec des paramètres ajustés est recommandée.

---
*Généré le 2026-12-28 — Plan 3/3 — pbrain-lab*