# switch

`Switch` : l'interrupteur. Il montre la valeur reçue et appelle `on_toggle` avec la valeur contraire.

## Qui fait quoi

- `builder.rs` : l'interrupteur et ses réglages.
- `view.rs` : le dessin.

La piste suit `.switchIndicator_9AraPt` : 48 x 24, bord de 1 px (gris à 20 % éteint, 12 % allumé) ;
éteinte, son fond est noir à 12 %.

Le bouton est le `rect` du SVG `.thumb_9AraPt` : 16 px, blanc dans les deux états, à 4 px du bord
intérieur à gauche quand l'interrupteur est éteint et à 3 px à droite quand il est allumé.
