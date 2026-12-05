# picture

## Qui fait quoi

- `gallery.rs` : `gallery` (les images d'un message, avec ses vidéos si demandé), `gallery_place`
  (« 2 / 3 ») et `full_picture_note`, la note sous l'image pas encore venue.
- `size.rs` : `natural_size`, la taille connue d'une image, et `fitted`, sa taille dans la
  fenêtre, avec `VIEW_SIDES` et `VIEW_ENDS` gardés autour.
