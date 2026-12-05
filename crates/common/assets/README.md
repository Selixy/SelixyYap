# assets

Les fichiers que les crates embarquent ou que les paquets recopient, sans code.

## Qui fait quoi

- `fonts/` : les polices des styles de nom d'affichage, avec leurs licences (`crates/common/look` les embarque, `scripts/release_package.py` copie les licences dans les paquets).
- `icons/` : les icônes SVG (`crates/gpui/kit/build.rs` en tire l'énumération `Icon`, la barre système prend `logo.svg`).
