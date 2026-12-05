# page

`Page` : l'en-tête en haut, puis une rangée avec les panneaux de début, le contenu (les enfants) et les panneaux de fin.

## Qui fait quoi

- `builder.rs` : la page et ses parties.
- `view.rs` : son dessin.
- `auth/` : `AuthPage`, la page de connexion du client web de Discord : le fond dégradé, le logo en haut à gauche et la carte centrée où l'appelant pose ses colonnes. `auth_box` en donne les couleurs (la page de connexion reste dans le thème sombre de Discord, quel que soit le thème choisi) et les mesures relevées sur la page web .

## Comment ça s'utilise

```rust
Page::new()
    .header(HeaderBar::new().icon(Icon::Hash).title(name))
    .child(timeline)
    .end(Panel::new(metrics::MEMBERS_WIDTH).child(members))
```
