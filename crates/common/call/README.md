# selixyyap-call

L'appel vocal sans dessin, pour la fenêtre GPUI.

## Qui fait quoi

- `src/stage/` : les tuiles de l'appel : ce qu'elles montrent, leur place et leur géométrie.
- `src/room/` : ce que l'état dit de l'appel et les phrases qui le décrivent.
- `src/controls/` : l'arrivée en appel, la sonnerie, les sons, les volumes et le temps d'appel.
- `src/media/` : les périphériques, le partage d'écran et le réveil à chaque image.

## Comment ça s'utilise

Des fonctions sur l'état et les types du cœur ; chaque fenêtre les dessine à sa façon.
