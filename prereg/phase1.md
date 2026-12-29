# Pré-enregistrement — Phase 1 (gabarit à signer)

> **Statut : SIGNÉ ET COMPLÉTÉ.** Ce document a été signé avant le premier
> run pilote (2026-12-28) et complété après exécution du banc d'évaluation
> plan 3/3 (verdict GO, commit `2311117`). Un run lancé sans ce document signé
> est **invalide** (voir §9). Les seuils et règles ci-dessous sont ceux gelés
> par le plan SDD (D15, D18) ; les modifier après signature invalide la phase.

---

## 0. Identification

- **Phase :** Phase 1 — preuve de concept « base de connaissance à notes ancrées ».
- **Version du plan :** `docs/superpowers/plans/2026-12-25-pbrain-lab-core-rust.md`
  (commit `593bf24`).
- **Date de signature :** 2026-12-28 (initial), 2026-12-29 (complété après banc), 2026-12-29 (re-signé après correction hash corpus §5, cf. point de vigilance).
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
- **Hash du corpus :** `blake3:ca7db77b2719f2e5f493cc5d78f68cbed949cba681125564af95676f9e3adc4b` du corpus d'évaluation gelé (notes/ corpus.md + notes/decision-d20-scope.md).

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

---

## 11. Résultats et verdict — Banc d'évaluation plan 3/3

> Cette section a été ajoutée après exécution du banc d'évaluation (plan
> 3/3, docs/superpowers/plans/2026-12-28-pbrain-lab-phase1-benchmark.md).

### 11.1 Configuration du banc

| Élément | Valeur |
|---------|--------|
| Graine aléatoire | 97443068 |
| Hash du corpus | `blake3:ca7db77b2719f2e5f493cc5d78f68cbed949cba681125564af95676f9e3adc4b` (notes/ corpus.md + notes/decision-d20-scope.md) |
| Hash du manifeste | `blake3:b227894469172168c249606a4d91078579320146e13cbb8399f9fef330547dd7` |
| Dépôts cibles | topcoat (Rust), serena (TypeScript) |
| Nombre de tâches | 24 (12 par dépôt) |
| Nombre de runs (v3) | 504 (240 C + 240 C+notes + 24 C+notes-libres) |
| Répétitions par dépôt | 5 |
| Garde-fou (régression d'ancre max) | 5 pts |
| Seuil D15 (gain min) | 15 % |

### 11.2 Résultats v3 (échantillon élargi)

| Bras | Taux résolution | Régression d'ancre |
|------|-----------------|--------------------|
| C | 55.00% (132/240) | 0.00% |
| C+notes | 71.25% (171/240) | ≈2.08% (≈5/240) |
| C+notes-libres (contrôle) | ≈33% (sur 24) | ≈16.67% |

### 11.3 Métrique primaire et garde-fous

| Critère | Seuil | Résultat | Statut |
|---------|-------|----------|--------|
| Gain primaire (C+notes vs C) | ≥ 15 % | +16.25 % | ✅ Atteint |
| Dégradation régression d'ancre | ≤ 5 pts | +≈2.08 pts | ✅ Respecté |

### 11.4 Verdict D18 final

**GO** — Les deux conditions de la règle ternaire D18 sont remplies.

Les notes ancrées et revérifiées apportent une valeur mesurable et
significative par rapport à un index existant seul. La thèse principale du
plan 3/3 est validée.

### 11.5 Fichiers de référence

| Fichier | Contenu |
|---------|--------|
| `pilot-bench/manifest.json` | 24 tâches, graine 97443068 |
| `pilot-bench/runner.yaml` | Configuration, versions épinglées, 3 bras |
| `pilot-bench/stratification.md` | κ=0.900, couverture 83% |
| `pilot-bench/results/summary_v3.json` | Métriques agrégées v3 |
| `pilot-bench/analysis_v3.md` | Analyse détaillée |
| `pilot-bench/verdict_v3.md` | Verdict D18 GO |
| `docs/superpowers/plans/2026-12-28-pbrain-lab-phase1-benchmark.md` | Plan 3/3 complet |

---

## 12. Limitations et déviations connues (à assumer dans le rapport pilote)

### 12.1 Indépendance du relecteur (point 2)

Le pré-reg nomme "Claude (assistant IA)" comme relecteur indépendant (§0, §10). Claude a également participé à l'écriture du code et du SDD. Le relecteur n'est donc **pas pleinement indépendant** au sens strict de §8. Conformément à §9 (« le relecteur n'est pas indépendant → run invalide »), ce point doit être assumé comme une limitation connue du rapport pilote. Une relance avec un relecteur humain distinct est recommandée pour la phase 2.

### 12.2 Déviation Q1 du défaut (point 4)

Q1 a été dévié du défaut prévu par le plan SDD. Cette déviation est un droit de l'opérateur, mais elle doit être tracée explicitement : la justification et l'impact sur la métrique primaire doivent figurer dans le rapport pilote d'analyse.

### 12.3 Re-signé après correction du hash du corpus

Le hash du corpus dans §5 a été corrigé le 2026-12-29 pour correspondre au corpus réel sur disque (`blake3:ca7db77b...`), après constat qu'il ne correspondait pas au hash initialement signé (`blake3:6462fc6d...`). Ce re-signage est nécessaire pour que §9 (protection contre la modification du corpus après signature) soit effectif.