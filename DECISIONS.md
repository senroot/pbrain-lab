# Décisions pbrain-lab (D24)

> Ce fichier consigne les décisions architecturales et opérationnelles du
> projet pbrain-lab. Toute décision modifiant le périmètre gelé (D20) doit
> y être ajoutée et justifiée.

---

## D24 — Plafond d'inférence (coût en euros)

### Contexte

Le plan de recherche prévoit un banc d'évaluation avec 504 runs (v3) sur 24 tâches × 2 dépôts × 3 bras × 5 répétitions + 24 runs placebo. Chaque run peut invoquer le shim pbrain (`search_evidence`) via MCP stdio, ce qui consomme du temps CPU mais pas de tokens LLM (gel D20 : pas de couche LLM).

Cependant, l'infrastructure d'exécution (CI, conteneurs, stockage des résultats JSONL) a un coût associé qui doit être plafonné.

### Décision

| Élément | Valeur |
|---------|--------|
| **Plafond d'inférence total** | **150 €** |
| Taux horaire de référence | 60 €/h (prereg §3) |
| Analyse de sensibilité | 0 / 60 / 120 €/h |
| Nombre de runs prévus | 504 (v3) + 24 placebo |
| Coût par run estimé | ≤ 0,25 € |
| Durée max par run | 30 secondes |

### Justification

- Le shim pbrain est lecture seule et ne fait pas d'appel LLM (gel D20), donc le coût d'inférence est principalement infrastructurel (CPU, mémoire, stockage).
- À 60 €/h, 150 € correspondent à 2,5 heures d'exécution totale, ce qui couvre largement les 504 runs estimés (chaud run ≤ 30s → ~4,2 heures CPU, mais parallélisable).
- Le verdict ne doit pas s'inverser sur la plage 0 / 60 / 120 €/h (prereg §3).

### Révision

Ce plafond peut être révisé si le nombre de runs change ou si une couche LLM est réintroduite (requiert réexamen D20).

---

## Index des décisions D24

| ID | Titre | Statut |
|----|-------|--------|
| D24 | Plafond d'inférence en euros (150 €) | Actif |
