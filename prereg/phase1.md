# Pré-enregistrement — Phase 1 (gabarit à signer)

> **Statut : GABARIT NON SIGNÉ.** Ce document doit être complété **et signé avant
> le premier run pilote**. Toute valeur entre `⟨…⟩` est à remplir ; toute case à
> cocher est à valider. Un run lancé sans ce document signé est **invalide** (voir
> §9). Les seuils et règles ci-dessous sont ceux gelés par le plan SDD
> (D15, D18) ; les modifier après signature invalide la phase.

---

## 0. Identification

- **Phase :** Phase 1 — preuve de concept « base de connaissance à notes ancrées ».
- **Version du plan :** `docs/superpowers/plans/2026-12-25-pbrain-lab-core-rust.md`
  (commit `⟨git_sha⟩`).
- **Date de signature :** ⟨AAAA-MM-JJ⟩.
- **Signataire (opérateur) :** ⟨nom⟩.
- **Relecteur indépendant :** ⟨nom — doit être distinct de l'opérateur⟩.

---

## 1. Critère principal unique

- **Métrique primaire :** ⟨unique — ex. part de tâches résolues sans régression
  d'ancre⟩. Une seule métrique décide du go/no-go ; les autres sont secondaires.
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

- **Horizons :** **10 / 50 / 200** unités d'œuvre (ou tokens, à préciser : ⟨…⟩).
- Le résultat est rapporté **par horizon** ; le verdict se porte sur l'horizon
  primaire ⟨lequel⟩.

---

## 5. Corpus gelé (graine + hash)

- **Graine aléatoire :** ⟨seed⟩ (doit être fijée avant le run).
- **Hash du corpus :** `blake3:⟨64 hex⟩` du corpus d'évaluation gelé.
- **Emplacement du corpus :** ⟨chemin⟩. Tout changement de corpus après signature
  invalide la phase.

---

## 6. Versions épinglées

- **Rust / toolchain :** ⟨rustc version, ex. 1.x.y⟩.
- **Dépendances clés :** ⟨versions de `Cargo.lock` pertinentes, ou « voir
  Cargo.lock au commit ⟨sha⟩ »⟩.
- **Modèle / harness d'évaluation (le cas échéant) :** ⟨id + version⟩.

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

- **Opérateur :** ⟨nom⟩ — signature : ⟨…⟩ — date : ⟨AAAA-MM-JJ⟩
- **Relecteur indépendant :** ⟨nom⟩ — signature : ⟨…⟩ — date : ⟨AAAA-MM-JJ⟩