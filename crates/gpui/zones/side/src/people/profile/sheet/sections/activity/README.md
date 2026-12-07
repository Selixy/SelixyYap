# activity

## Qui fait quoi

- `card.rs` : `activities`, une carte par activité (fond translucide, « Joue à », grande image, nom, durée), placée après la collection de jeux comme dans le panneau du web. Le menu « ⋯ » de l'en-tête du web n'est pas repris : il n'a pas d'effet chez nous.
- `elapsed.rs` : `elapsed_clock`, la durée écoulée en `mm:ss` (ou `h:mm:ss`), calculée au rendu, sans minuterie : elle ne bouge qu'au prochain rendu (économie de batterie). Le format au-delà d'une heure n'est pas relevé sur le web.
