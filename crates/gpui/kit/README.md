# selixyyap-gpui-kit

Le thème, la mise en page et les éléments génériques de la fenêtre GPUI. Les classes et les mesures se calquent sur celles du client Discord.

## Qui fait quoi

- `src/theme/` : couleurs et mesures.
- `src/common/` : les icônes (`Glyph`), la règle des émojis (`Twemoji`) et les types d'évènements. `Icon`, `Assets` et les émojis viennent de `crates/gpui/constants`.
- `src/layout/` : `Page`, `Panel`, `HeaderBar`, `Scroller`, `ListItem`, `SectionTitle`.
- `src/elements/` : `Button`, `IconButton`, `Switch`, `TextInput`, `Badge`, `Separator`, `Spinner`, `Tooltip`, `Popout`, `FormatBar`, `Menu`, `Modal`.

## Comment ça s'utilise

Tout s'importe depuis la racine (`selixyyap_gpui_kit::Button`), les mesures par `selixyyap_gpui_kit::metrics`.

Le programme déclare la source d'assets, sans quoi les icônes ne se dessinent pas :

```rust
Application::new().with_assets(Assets::over(dossier))
```

Les textes affichés viennent de l'appelant.
