# picture

## Qui fait quoi

- `gallery.rs` : `gallery` (les images d'un message, avec ses vidéos si demandé), `gallery_place`
  (« 2 / 3 ») et `full_picture_note`, la note sous l'image pas encore venue.
- `size.rs` : `natural_size`, la taille connue d'une image (celle de la pièce jointe d'abord,
  pour qu'elle ne change pas quand l'image entière arrive), et `fitted`, sa taille dans la
  fenêtre, la règle du client web : la plus large de deux boîtes, jamais agrandie, puis l'image
  contenue une seconde fois dans cette boîte, avec un arrondi à chaque passe (modules 967758 et
  515718).
- `square.rs` : `square`, le carré du milieu d'une image, pour les vignettes : GPUI peint une image
  « Cover » hors de sa boîte, et les vignettes se recouvraient. Une vignette de GIF ne bouge donc
  pas.
