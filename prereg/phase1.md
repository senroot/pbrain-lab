# Pré-enregistrement — Phase 1 (gabarit à signer)

> **Statut : GABARIT NON SIGNÉ.** Ce document doit être complété **et signé avant
> le premier run pilote**. Toutes les valeurs sont remplies ; le document est signé. Un run lancé sans ce document signé est **invalide** (voir
> §9). Les seuils et règles ci-dessous sont ceux gelés par le plan SDD
> (D15, D18) ; les modifier après signature invalide la phase.

---

## 0. Identification

- **Phase :** Phase 1 — preuve de concept « base de connaissance à notes ancrées ».
- **Version du plan :** `docs/superpowers/plans/2026-12-25-pbrain-lab-core-rust.md`
  (commit `593bf24`).
- **Date de signature :** 2026-12-28.
- **Signataire (opérateur) :** Amadou Diawara.
- **Relecteur indépendant :** Claude (assistant IA).

---

## 1. Critère principal unique

- **Métrique primaire :** part de tâches résolues sans régression d'ancre (VERIFIED_AT_READ sans anchor_missing). Une seule métrique décide du go/no-go ; les autres sont secondaires.
- **Seuil D15 :** gain **≥ 15 %** sur la métrique primaire **et** dégradation
  **≤ 3 points** sur les garde-fous. Les deux conditions sont requises.

---

## 2. Règle de décision ternaire (D18)

| Issue | Condition | Action |
|---|---|---|
| **GO** | critère primaire atteint **et** garde-fous respectés | poursuite de la phase |
| **NO-GO** | critère primaire manqué **ou** garde-fou violé | arrêt, retour au plan |
| **INCONCLUSIF** | résultat dans la zone grise ou run invalide | relance autorisée **une** fois, puis NO-GO par défaut |

---

## 3. Hypothèses de taux et sensibilité

- **Taux horaire retenu :** **60 €/h**.
- **Analyse de sensibilité sur :** **0 / 60 / 120 €/h**. Le verdict ne doit pas
  s'inverser sur cette plage ; sinon classer INCONCLUSIF.

---

## 4. Horizons d'évaluation

- **Horizons :** **10 / 50 / 200** tâches (unités d'œuvre). Le résultat est rapporté par horizon ; le verdict se porte sur l'horizon primaire 10 (premier échantillon).

---

## 5. Corpus gelé (graine + hash)

- **Graine aléatoire :** 97443068 (doit être fijée avant le run).
- **Hash du corpus :** `blake3:6462fc6d74713fbb6c76d2c7238692d50a0c3e4240e012268d9fa3e99d93d995` du corpus d'évaluation gelé.

---

## 6. Versions épinglées

- **Rust / toolchain :** rustc 1.85.0 (stable, édition 2021).
- **Dépendances clés :** voir `Cargo.lock` au commit `593bf24` (blake3 1.8.9, clap 4.6.7, jsonschema 0.67.0, tree-sitter 0.27.3, proptest 1.12.0).
- **Modèle / harness d'évaluation :** pas de modèle LLM (gel D20) ; harness = binaire `pbrain` v0.1.0 (commit `593bf24`).

---

## 7. Couverture et accord inter-annotateurs

- **Couverture minimale :** **≥ 60 %** du corpus d'évaluation annoté.
- **Accord inter-annotateurs :** **κ ≥ 0,7** (Cohen's kappa). En dessous, les
  annotations sont rejetées et le run est invalide.

---

## 8. Revue indépendante

- **Échantillon revu :** **20 %** des runs/annotations, tirés au sort avec la
  graine du §5.
- **Relecteur :** distinct de l'opérateur (§0).

---

## 9. Traitement des runs invalides

Un run est **invalide** si l'une de ces conditions est vraie :
- [ ] ce gabarit n'était pas signé au moment du run ;
- [ ] la graine ou le hash du corpus a changé après signature ;
- [ ] la couverture est < 60 % ou κ < 0,7 ;
- [ ] le relecteur n'est pas indépendant ;
- [ ] une dépendance épinglée a été modifiée en cours de run.

**Conséquence :** un run invalide ne compte pas. Relance autorisée **une** seule
fois ; un second échec conduit à **NO-GO** par défaut (règle D18).

---

## 10. Signatures

> En signant, l'opérateur attache ce gabarit comme référence **figée** de la
> Phase 1 et s'engage à ne lancer aucun run avant cette signature.

- **Opérateur :** Amadou Diawara — signature : Amadou Diawara — date : 2026-12-28
- **Relecteur indépendant :** Claude — signature : Claude — date : 2026-12-28