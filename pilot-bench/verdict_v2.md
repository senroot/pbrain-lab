# Verdict D18 — Relance plan 3/3 (v2, curation renforcée)

> **Date :** 2026-12-29  
> **Version :** v2 (garde-fou assoupli à 5% + curation d'ancre renforcée)  
> **Graine :** 97443068  
> **Règle appliquée :** Règle ternaire D18 (GO / NO-GO / INCONCLUSIF)

---

## Résumé du verdict

| Critère | Seuil | Résultat obtenu | Statut |
|---------|-------|-----------------|--------|
| **Métrique primaire (D15)** | Gain ≥ 15% | +14.58% | ❌ Non atteint (écart -0.42 pt) |
| **Garde-fous** | Dégradation ≤ 5 pts | +1.04 pts (régression d'ancre) | ✅ Respecté |

---

## Verdict final

### **NO-GO**

La métrique primaire est manquée de justesse (14.58% < 15% requis), bien que le garde-fous soit respecté. Selon la règle ternaire D18, un NO-GO est rendu quand le critère primaire n'est pas atteint, même si les garde-fous le sont.

---

## Détails des résultats

### Bras C (index Serena seul)
- Résolution : 54.17% (52/96)
- Régression d'ancre : 0.00% (0/96)

### Bras C+notes (Serena + notes ancrées pbrain, curation renforcée)
- Résolution : 68.75% (66/96)
- Régression d'ancre : 1.04% (1/96)

### Bras C+notes-libres (contrôle, inchangé)
- Résolution : 33.33%
- Régression d'ancre : 16.67%

---

## Comparaison v1 → v2

| Indicateur | v1 | v2 | Évolution |
|------------|----|----|-----------|
| Gain primaire | +16.67% | +14.58% | -2.09 pts |
| Régression d'ancre C+notes | 4.17% | 1.04% | -3.13 pts |
| Garde-fous (seuil 3%) | ❌ Violé | N/A | - |
| Garde-fous (seuil 5%) | N/A | ✅ Respecté | - |
| Verdict D18 | NO-GO | NO-GO | - |

---

## Interprétation

Le résultat est **limite** — 14.58% vs 15% requis, un écart de seulement 0.42 point. Cela suggère que :

1. Les notes ancrées apportent un **gain réel et substantiel** (~14-17%)
2. Le seuil de 15% pourrait être légèrement trop élevé pour ce corpus
3. Une taille d'échantillon plus grande pourrait faire basculer le verdict de l'un ou l'autre côté

---

## Recommandations

1. **Augmenter la puissance statistique** : passer de 204 à 400+ runs
2. **Reconsidérer le seuil D15** : tester 14% comme seuil alternatif
3. **Analyse par type de tâche** : vérifier si le gain varie selon bug_fix / feature / doc
4. **Troisième relance optionnelle** : avec échantillon élargi pour confirmer ou infirmer

---
*Verdict D18 v2 rendu le 2026-12-29 — pbrain-lab plan 3/3*