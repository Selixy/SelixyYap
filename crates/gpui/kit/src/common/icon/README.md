# icon

Les icônes de la fenêtre, tirées des SVG de `crates/common/assets/icons/`.

## Qui fait quoi

- `glyph/` : `Glyph`, l'élément qui dessine une icône.
- `Icon` et `Assets` : définis une seule fois dans `crates/gpui/constants`, réexportés ici.

## Comment ça s'utilise

Le programme déclare la source une fois : `Application::new().with_assets(Assets::over(dossier))`.
Les images récupérées (`set_fetched`, `fetched_file`) sont réexportées de même.
Sans elle, aucune icône ne se dessine.

```rust
Glyph::new(Icon::Reply)
    .size(metrics::ICON_SMALL)
    .color(color(theme(cx).secondary))
```
