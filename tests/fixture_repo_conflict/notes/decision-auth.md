---
id: "decision-auth-atomicity"
type: "decision"
status: "conflict"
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

# Décision — atomicité du refresh d'authentification (position A)

Le refresh du jeton d'authentification doit être **atomique** : lecture de
l'ancien jeton, émission du nouveau, et rotation dans une seule transaction.

Position A : l'atomicité est non négociable (incident de production 2024).
En conflit direct avec la position B sur la même portée et le même type.