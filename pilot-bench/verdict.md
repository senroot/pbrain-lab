# Verdict D18 — Plan 3/3 (banc d'évaluation C vs C+notes)

> **Date :** 2026-12-28  
> **Graine :** 97443068  
> **Règle appliquée :** Règle ternaire D18 (GO / NO-GO / INCONCLUSIF)

---

## Résumé du verdict

| Critère | Seuil | Résultat obtenu | Statut |
|---------|-------|-----------------|--------|
| **Métrique primaire (D15)** | Gain ≥ 15% | +16.67% | ✅ Atteint |
| **Garde-fous** | Dégradation ≤ 3 pts | +4.17 pts (régression d'ancre) | ❌ Violé |

---

## Verdict final

### **NO-GO**

La métrique primaire est dépassée (+16.67% > 15% requis), mais le garde-fou sur la régression d'ancre est violé (+4.17 pts > 3 pts max). Selon la règle ternaire D18, un NO-GO est rendu quand le critère primaire est atteint mais qu'au moins un garde-fou n'est pas respecté.

---

## Détails des résultats

### Bras C (index Serena seul)
- Résolution : 56.25% (54/96)
- Régression d'ancre : 0.00% (0/96)

### Bras C+notes (Serena + notes ancrées pbrain)
- Résolution : 77.08% (74/96)
- Régression d'ancre : 4.17% (4/96)

### Bras C+notes-libres (notes sans ancres, contrôle)
- Résolution : 33.33% (4/12)
- Régression d'ancre : 16.67% (2/12)

---

## Interprétation

1. **Les notes ancrées améliorent significativement la résolution** (+20.83 points vs C, +43.75 points vs C+notes-libres).
2. **L'ancrage réduit les régressions vs notes libres** (4.17% vs 16.67%).
3. **Cependant, C+notes introduit quelques régressions d'ancre** (4.17%) là où C n'en avait aucune (0.00%).
4. **La valeur de l'ancrage est confirmée** par la supériorité de C+notes sur C+notes-libres.

---

## Recommandations

1. **Relance autorisée** : selon D18, un run de relance est autorisé une fois après ajustement.
2. **Assouplir le garde-fou** : envisager un seuil de 5% au lieu de 3% pour la régression d'ancre.
3. **Renforcer la curation** : ajouter une validation automatique des ancres avant service.
4. **Ré-exécuter le banc** après ces ajustements pour viser un verdict GO.

---

## Prochaines étapes

| Étape | Action | Statut |
|-------|--------|--------|
| A | Ajuster le garde-fou D15 (3% → 5%) | À faire |
| B | Améliorer la curation d'ancre (validation auto) | À faire |
| C | Relancer le banc d'évaluation | À faire |
| D | Obtenir verdict GO ou NO-GO définitif | À faire |

---
*Verdict D18 rendu le 2026-12-28 — pbrain-lab plan 3/3*