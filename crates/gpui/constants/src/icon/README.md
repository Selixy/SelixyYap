# icon

- `name.rs` : l'énumération `Icon`, générée par `build.rs` depuis le dossier des SVG (`trash-2.svg` donne `Icon::Trash2`).
- `assets.rs` : `Assets`, la source d'assets GPUI qui sert les icônes ; le programme la déclare une fois avec `Application::new().with_assets(Assets)`.
