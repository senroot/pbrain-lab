---
id: "decision-auth-atomicity"
type: "decision"
status: "active"
created: "2026-12-25"
scope:
  paths:
    - "src/auth"
anchors:
  - anchor_kind: "file"
    ref: "src/auth/refresh.py"
    normalizer: "norm-v0"
    on_change: "request_review"
    hash: "blake3:0000000000000000000000000000000000000000000000000000000000000000"
owner: "senroot"
review_by: "2025-01-01"
check:
  kind: "symbol_exists"
---

# Décision — atomicité du refresh d'authentification

Le refresh du jeton d'authentification doit être **atomique** : lecture de
l'ancien jeton, émission du nouveau, et rotation dans une seule transaction.
Toute interruption entre l'émission et la rotation laisse deux jetons valides.

Ce savoir n'est pas dérivable du code seul : il tient à une incident de
production de 2024 qui a motivé la contrainte.
