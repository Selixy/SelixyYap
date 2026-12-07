# engine

- `build.rs` : `animated` (selon la règle) et `animated_with` (`Playback` : l'instant de départ et
  le nombre de lectures, pour les effets de profil, que leur propre réglage coupe en amont).
- `draw.rs` : la peinture de l'image du moment, `Playback`, et `paint_inline` pour les émojis posés
  dans un texte.
- `schedule.rs` : le réveil à l'échéance de l'image suivante. Plusieurs images sous un même
  identifiant partagent un réveil : le plus proche l'emporte.

Rien n'est armé hors de la zone visible ni quand la fenêtre n'a pas le focus ; la reprise du focus
redessine et relance. Le minuteur disparaît avec l'élément.
