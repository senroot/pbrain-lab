# `norm-v0` — Spec de normalisation des ancres (gelée)

**Version :** norm-v0 · **Statut :** gelée (gel D21, consolidation v3) · **Hash :** BLAKE3 complet

Ce document est la source de vérité de la normalisation des ancres `signature` et
`body_normalized` et du hash des ancres `file`. Il est consumed par
`src/norm.rs` et doit rester synchronisé avec lui. Toute modification = nouvelle
version (`norm-v1`), jamais une modification silencieuse.

## 1. Format de hash

Tout hash d'ancre est de la forme :

```
blake3:<64 hex minuscules>
```

Motif de contrôle : `^blake3:[0-9a-f]{64}$` (divergence #7 — BLAKE3 complet,
pas de sha256 tronqué ; imposé par le schéma `note.schema.json`, champ `hash`).

Le hash est calculé **à la capture** (moment où la note est écrite), jamais à la
lecture. La re-vérification compare le hash courant (recalculé) au hash capturé.

## 2. Normaliseurs

| anchor_kind | normalizer_id | Calcul |
|---|---|---|
| `file` | `raw/norm-v0` | BLAKE3 des **octets bruts** du fichier. Aucune normalisation. |
| `signature` | `ts-python@0.25.0/norm-v0` | Span de signature → NFC → runs d'espaces réduits à un espace → strip → BLAKE3. |
| `body_normalized` | `ts-python@0.25.0/norm-v0` | Nœud complet de la définition → commentaires retirés → NFC → runs d'espaces réduits → strip → BLAKE3. |

Motif de contrôle des identifiants de normaliseur (Qwen) :
`^(ts-[a-z0-9_]+@[0-9.]+/norm-v[0-9]+|raw/norm-v0)$`

## 3. Règles de normalisation texte (norm-v0)

Appliquées dans cet ordre, exactement :

1. **NFC** — normalisation Unicode (forme canonique de composition).
2. **Runs d'espaces réduits** — toute suite d'espaces/blancs (y compris
   retours à la ligne et tabulations) est réduite à **un seul espace**.
3. **Strip** — suppression des espaces en début et fin.

Puis BLAKE3 sur les octets UTF-8 du texte normalisé.

**Docstrings conservées.** norm-v0 est un normaliseur *conservateur* : il
signale davantage de changements (moins de faux « inchangé »). Les docstrings
font partie du corps et sont hashées telles quelles (choix Qwen B.2.3).

## 4. Règles d'extraction Python (tree-sitter)

Grammaire : `tree-sitter-python` 0.25.0 (divergence #8 — tree-sitter, pas
`ast` ; incrément 0 : Python uniquement).

- **Symbole ciblé.** L'entrée `src` d'un normaliseur signature/body est le code
  source d'une **définition de symbole**, extraite par le consommateur (ex.
  Tâche 3 via tree-sitter). La **première définition de niveau racine** du
  parse est normalisée : `function_definition`, `class_definition`, ou
  `decorated_definition` (dans ce cas la définition interne est retenue —
  **les décorateurs sont exclus de la signature** : ce sont des métadonnées,
  pas l'identité du symbole).
- **Span de signature** (`normalize_signature`) :
  - `function_definition` : du début du nœud jusqu'à la fin de l'annotation de
    retour (`return_type`) si présente, sinon jusqu'à la fin des paramètres
    (`parameters`). Inclut le mot-clé `def`/`async def`, le nom, les paramètres
    et l'annotation de retour ; **exclut le corps**.
  - `class_definition` : du début du nœud jusqu'à la fin des superclasses
    (`superclasses`) si présentes, sinon jusqu'à la fin du nom.
- **Corps normalisé** (`body_normalized`) : le span complet du nœud de la
  définition (`start_byte..end_byte`), commentaires retirés.
- **Retrait des commentaires** : tout nœud `comment` (récursivement) à l'intérieur
  du span est remplacé par **un espace** (les mots voisins ne se collent pas).
- **Aucune définition trouvée** → le normaliseur retourne `None` (le
  consommateur retombe sur l'ancre `file`).

## 5. Support des langages

- **Incrément 0 : Python uniquement** (`lang == "python"`). Pour tout autre
  langage, `normalize_signature`/`normalize_body` retournent `None` et les
  ancres retombent sur l'ancre `file` (divergence #8, jusqu'à D4/phase 4).
- `normalizer_id(lang)` émet `ts-<lang>@0/norm-v0` pour les langages non
  supportés (version non résolue) ; en pratique l'incrément 0 n'émet pas
  d'ancre signature/body pour ces langages.

## 6. Déterminisme et stabilité

- À octets égaux → hash égaux (BLAKE3 est déterministe).
- Deux fichiers différents → hash différents (sauf collision BLAKE3, négligeable).
- La normalisation ne dépend pas de l'horloge, de l'état du dépôt, ni de
  l'ordre de parcours du système de fichiers : elle est fonction pure du contenu.