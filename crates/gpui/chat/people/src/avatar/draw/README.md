# draw

Le dessin d'un avatar.

## Qui fait quoi

- `render.rs` : l'assemblage, la marque (le logo l'emporte sur la pastille) et
  le clic.
- `layers.rs` : l'image ronde, ou l'initiale sur le fond des avatars, et la
  décoration, un cinquième plus large et centrée.

## Comment

Les images viennent de `ChatContext::pictures`.

Un avatar `fetched:avatars/NOM` (Clyde) se lit dans les images de `scripts/fetch-logos`
(`layers.rs`) ; absent, l’avatar montre les initiales.
