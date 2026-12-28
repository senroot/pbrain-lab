---
id: "decision-d20-scope"
type: "decision"
status: "active"
created: "2026-12-28"
scope:
  paths:
    - "src"
    - "contracts"
anchors:
  - anchor_kind: "file"
    ref: "contracts/note.schema.json"
    normalizer: "norm-v0"
    on_change: "request_review"
    hash: "blake3:bc331ac15cffc698a88822ac12f3e651ffa0c9d735a9ae8500ba822407385cd2"
owner: "senroot"
check:
  kind: "manual_review"
derived_from:
  commit: "a38e6ae"
  note: "D20 — gel de périmètre (consolidation_avis_v3_et_gel.md §3)"
---

# Décision — D20 : gel de périmètre (incrément 0)

## Contexte

Le projet pbrain-lab vise à prouver ou réfuter qu'il vaut la peine de servir des
notes ancrées et revérifiées, avant tout moteur de faits. Cette preuve nécessite
un périmètre strictement contrôlé pour isoler la valeur de l'ancrage.

## Décision

**L'incrément 0 (squelette notes-only) est gelé avec les exclusions suivantes :**

### Exclus (déclencheurs de réexamen dans la consolidation D20)

- **SQLite** : pas de base de données persistante
- **Tree-sitter index complet** : seul le parseur de normalisation est utilisé, pas d'index complet
- **Couche LLM** : aucune génération ou compréhension par modèle de langage
- **Écriture MCP** : l'écriture se fait uniquement via CLI (`capture` → `proposals/`)
- **Export committé** : pas d'export automatique vers git
- **Réseau / télémétrie** : aucune communication externe
- **Identité persistante des symboles** : régressée à hypothesis (pas de tracking d'identité)
- **Contrats inter-langages** (`serves`/`consumes`) : hypothèse H4 hors MVP

### Inclus

- Validation de notes ancrées (schéma `note-v0.1`, enums gelés D21)
- Ré-ancrage 3 étages (file, signature, body_normalized) avec hash BLAKE3
- `doctor` : vérification des ancres, revue en retard, propositions en attente
- Shim MCP lecture seule (`search_evidence`)
- Chemin d'écriture durci (`capture` → `proposals/`, scan secrets, promotion git manuelle)

## Rationale

Ce périmètre permet de **prouver ou réfuter** la thèse principale (savoir non
dérivable du code ancré + faits recalculables servis avec preuve et fraîcheur)
sans confondre la valeur de l'ancrage avec la valeur d'autres mécanismes
(index complet, LLM, base de données).

## Conséquences

- **Bras principal C+notes** : index existant + shim MCP stdio d'un seul outil
  `search_evidence` qui lit `notes/*.md`, vérifie les ancres à la lecture, et
  répond dans l'enveloppe §5.11.
- **Bras de contrôle C+notes-libres** : mêmes corps de notes, **sans ancres ni
  statut**, injectés en continu. Isole la valeur de l'**ancrage** de la valeur
  du simple contenu.

## Références

- Consolidation des avis v3 : `version3/consolidation_avis_v3_et_gel.md` §3 (D20)
- Plan d'implémentation : `docs/superpowers/plans/2026-12-25-pbrain-lab-core-rust.md`