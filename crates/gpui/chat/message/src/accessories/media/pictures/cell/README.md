# cell

La case d'une image ou d'une vidéo d'un message.

- `frame.rs` : le fond arrondi, l'image et, au survol, l'étoile.
- `face.rs` : aperçu, cache de spoiler, téléchargement, aperçu indisponible, signe de lecture
  d'une vidéo. La case d'un message en cours d'envoi montre l'aperçu lu dans le fichier local et
  ne réagit pas au clic.
- `star.rs` : l'étoile de favori d'un GIF (`attachment.gif`), en haut à gauche
  (`.imageAccessory_W6wEGA` : 6 px, 6 px). Bouton de 32 px, rayon 5, fond
  `--background-base-low`, icône de 20 (`.gifFavoriteButton_cT9zhv`), jaune `--yellow-300` au
  survol et quand le GIF est en favori. Info-bulles « Ajouter aux favoris » et « Retirer des
  favoris ». Elle n'apparaît qu'au survol de l'image.

Le glissement de 16 px et le fondu à l'apparition, ainsi que l'onde au moment de l'ajout, ne sont
pas rendus.
