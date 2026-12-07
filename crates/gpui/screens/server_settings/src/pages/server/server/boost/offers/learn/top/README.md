# top

- `hero.rs` : icône, nom, nombre de boosts, grand titre en majuscules et « Booster ce serveur ».
- `float.rs` : la barre flottante (icône, nom, « Booster ce serveur ») posée en bas de la page.
  Comme sur le web, elle paraît dès que le haut du premier bouton sort de l'écran
  (`BOOST_BAR_AFTER` est la place de ce bouton chez nous). Le flou de fond du web manque : GPUI
  n'en a pas. Le halo coloré autour du bouton manque aussi : le web l'anime en continu (fichier
  Rive flouté), ce que la fenêtre ne fait pas.
- `video.rs` : l'affiche de la vidéo et son bouton de lecture.
