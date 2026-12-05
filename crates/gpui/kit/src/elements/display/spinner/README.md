# spinner

`Spinner` : trois points qui s'allument l'un après l'autre. Il redessine à chaque pas d'une minuterie, qui s'arrête dès qu'il n'est plus dessiné et qui ne fait rien tant que la fenêtre n'a pas le focus. `Spinner::typing` donne l'indicateur de saisie du client web (points de 7 px, écart de 2 px).

## Qui fait quoi

- `pulse.rs` : la minuterie.
- `dots.rs` : le dessin et les réglages.
