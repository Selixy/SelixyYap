# draw

Le dessin d'un pseudo, d'après `[dfb989]` de Discord.

## Qui fait quoi

- `render.rs` : le texte, sa police, l'animation, le souligné au survol et le clic.
- `letters.rs` : une couleur par lettre pour dégradé, lueur, prisme et gummy.
- `layers.rs` : les copies décalées sous le texte pour néon, toon et pop.
- `gummy.rs` : les lettres écrasées pendant l'animation du gummy : chaque glyphe est étiré en
  largeur et en hauteur autour du centre de sa lettre (`Window::paint_glyph_transformed`), sans
  changer la place des autres, comme le `transform: scaleX() scaleY()` du web.

## Comment

Dans un serveur (`Name::server`), seule la police du style compte et la couleur
est celle du rôle. Les effets se montrent au survol du pseudo, ou de la zone que l'hôte donne.
