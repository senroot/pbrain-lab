---
id: "decision-auth-rotation"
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

# Décision — fenêtre de rotation du refresh d'authentification (position B)

Le refresh du jeton d'authentification autorise une **fenêtre de chevauchement**
entre l'ancien et le nouveau jeton pour tolérer les retries réseau.

Position B : la fenêtre de chevauchement est requise (retries idempotents).
En conflit direct avec la position A sur la même portée et le même type.