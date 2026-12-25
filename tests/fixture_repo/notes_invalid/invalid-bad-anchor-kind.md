---
id: "invalid-note-bad-anchor"
type: "decision"
status: "active"
created: "2026-12-25"
scope:
  paths:
    - "src/auth"
anchors:
  - anchor_kind: "body_and_signature"
    ref: "src/auth/refresh.py"
    on_change: "inform"
---

# Note invalide — anchor_kind hors enum D21

`body_and_signature` n'existe pas dans l'enum `anchor_kind` de D21 ; cette note
doit être rejetée par la validation de schéma.
