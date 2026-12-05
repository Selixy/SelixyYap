# card

`Card` : une carte arrondie avec bordure fine et ombre légère, un en-tête teinté facultatif, puis des sections séparées par un trait. Le fond passe au niveau plus clair au survol.

## Qui fait quoi

- `builder.rs` : la carte, son en-tête (`head`) et ses sections (`section`).
- `colors.rs` : ses quatre couleurs (`card_rest`, `border_subtle` et `card_head_ground` pour les autres éléments qui reprennent le fond, le trait et le fond de l'en-tête), celles des variables `--background-base-low`, `--background-surface-higher`, `--background-mod-muted` et `--border-subtle` du client web, mélangées à la base du thème client quand il y en a un.
- `view.rs` : son dessin ; l'en-tête et chaque section ont 16 px de marge intérieure.

## Comment ça s'utilise

```rust
Card::new("friend-card")
    .head(header_row)
    .section(game_row)
```
