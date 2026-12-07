# picture

Toute image qui peut bouger (GIF, WebP, APNG, émoji, autocollant, avatar, bannière) se dessine
ici. Un endroit dit seulement ce qu'il montre ; la règle décide s'il joue.

- `rule/` : `Motion` (ce que montre l'endroit), `Animations` (les réglages) et la règle.
- `engine/` : les éléments `animated`, `animated_with` et `paint_inline`.
- `cadence/` : l'image à montrer à un instant donné.

`img()` de GPUI ne garde l'image courante que s'il a un identifiant : sans lui, un GIF reste sur
sa première image. Une image qui peut bouger passe donc par `animated`, jamais par `img()`.
