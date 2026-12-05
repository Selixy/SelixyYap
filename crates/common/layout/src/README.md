# src

La racine de la crate : elle déclare les modules et réexporte leur API, avec `LAYOUT`, le nom du fichier.

## Qui fait quoi

- `lib.rs` : les déclarations.
- `kept/` : le contenu de `layout.json`.
- `file/` : la lecture et l'écriture.
- `apply/` : l'application des réglages.
