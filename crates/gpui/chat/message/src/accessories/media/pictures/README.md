# pictures

## Qui fait quoi

- `layout/` : la découpe de la mosaïque.
- `size.rs` : la taille d'un média avant son chargement, tirée des dimensions de l'API.
- `gallery.rs` : la galerie des images et vidéos d'un emplacement, et la vignette.
- `cell.rs` : une case : aperçu, cache de spoiler, téléchargement, aperçu indisponible,
  signe de lecture d'une vidéo. La case d'un message en cours d'envoi montre l'aperçu lu dans le
  fichier local et ne réagit pas au clic.

## Comment

La case d'un média a sa taille finale dès le premier dessin : les dimensions fournies par l'API
(`width`, `height`) sont bornées comme chez Discord, puis le fond de chargement du chat la remplit
jusqu'à l'arrivée de l'image. Les bornes sont 550 x 350 pour une pièce jointe, 400 x 300 pour
l'image ou la vidéo d'un aperçu (400 x 450 pour TikTok et les shorts YouTube), 80 x 80 pour sa
miniature. Des dimensions à zéro valent des dimensions absentes, et l'affiche d'une vidéo d'aperçu
reprend celles de la vidéo quand sa vignette n'en a pas. Sans dimensions, la case part de 350 x 350, la taille de repli de Discord. La hauteur
suit la largeur par le rapport d'aspect, comme `aspect-ratio` sur le web.
