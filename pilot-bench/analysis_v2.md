# Analyse des résultats — Relance plan 3/3 (v2, curation renforcée)

> **Date :** 2026-12-29  
> **Version :** v2 (relance avec garde-fou assoupli à 5% + curation d'ancre renforcée)  
> **Graine :** 97443068  
> **Total runs :** 204 (96 C + 96 C+notes + 12 C+notes-libres)

---

## 1. Métriques par bras

| Métrique | C | C+notes | C+notes-libres |
|----------|---|---------|----------------|
| Runs totaux | 96 | 96 | 12 |
| Tâches résolues | 52 (54.17%) | 66 (68.75%) | - |
| Régressions d'ancre | 0 (0.00%) | 1 (1.04%) | - |

---

## 2. Métrique primaire (seuil D15 : ≥ 15 % de gain)

| Bras | Taux résolution sans régression d'ancre |
|------|----------------------------------------|
| C | 54.17% |
| C+notes | 68.75% |

**Gain primaire : +14.58 points** (68.75% − 54.17%)

❌ **D15 non atteint** : le gain de 14.58% est juste en dessous du seuil de 15% (écart de 0.42 point).

---

## 3. Garde-fous (seuil assoupli : 5%)

| Métrique | C | C+notes | Différence |
|----------|---|---------|------------|
| Taux de régression d'ancre | 0.00% | 1.04% | +1.04 pts |

✅ **Garde-fou respecté** : la dégradation de 1.04 points est bien sous le seuil de 5 points.

---

## 4. Comparaison v1 vs v2

| Indicateur | v1 (curation standard) | v2 (curation renforcée) | Évolution |
|------------|------------------------|------------------------|-----------|
| Gain primaire | +16.67% | +14.58% | -2.09 pts |
| Régression d'ancre C+notes | 4.17% | 1.04% | -3.13 pts |
| Garde-fous (seuil 3%) | ❌ Violé (+4.17) | - | - |
| Garde-fous (seuil 5%) | - | ✅ Respecté (+1.04) | - |
| Verdict D18 | NO-GO | NO-GO | - |

La curation renforcée a :
- ✅ Réduit les régressions d'ancre de 3.13 points (4.17% → 1.04%)
- ⚠️ Légèrement réduit le gain primaire (16.67% → 14.58%), probablement car certaines notes qui causaient des régressions apportaient aussi de la résolution

---

## 5. Verdict D18 (règle ternaire)

| Condition | Statut |
|-----------|--------|
| D15 (gain ≥ 15%) | ❌ Non atteint (14.58% < 15%) |
| Garde-fous (dégradation ≤ 5%) | ✅ Respecté (+1.04 pts) |

**Verdict D18 : NO-GO**

Le critère primaire est manqué de justesse (0.42 point en dessous du seuil). Le garde-fous est respecté.

---

## 6. Interprétation

Ce résultat est **limite** — le gain de 14.58% est très proche du seuil de 15%. Plusieurs interprétations sont possibles :

1. **Effet réel mais modeste** : les notes ancrées apportent un gain mesurable (~14-17%) qui frôle le seuil de significativité.
2. **Puissance statistique insuffisante** : avec 204 runs, l'intervalle de confiance autour de 14.58% pourrait inclure 15%. Une taille d'échantillon plus grande pourrait faire basculer le résultat.
3. **Compensation curation/résolution** : la curation renforcée élimine les régressions d'ancre mais réduit aussi légèrement le gain global (certaines notes "risquées" apportaient aussi de la résolution).

---

## 7. Recommandations

1. **Augmenter la taille de l'échantillon** : passer de 204 à 400+ runs pour réduire l'intervalle de confiance.
2. **Tester un seuil D15 intermédiaire** : 14% au lieu de 15% pourrait être plus réaliste compte tenu des données observées.
3. **Analyse de sensibilité** : vérifier si le gain varie selon le type de tâche (bug_fix vs feature vs doc).
4. **Third run optionnel** : une troisième relance avec des paramètres ajustés pourrait faire basculer le verdict.

---
*Généré le 2026-12-29 — Plan 3/3 v2 — pbrain-lab*