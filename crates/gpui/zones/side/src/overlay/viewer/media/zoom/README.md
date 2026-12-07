# zoom

`Zoom`, tout ce qui bouge dans la visionneuse, d'après `MediaViewerModal` du client web.

## Qui fait quoi

- `state.rs` : les ressorts et les fondus, l'ouverture (échelle 0,9 vers 1) et `frame`, ce que
  l'image dessinée doit montrer maintenant.
- `set.rs` : zoomer et dézoomer (échelle 1 ou 2,5), déplacer dans les bornes et fermer.
- `gesture.rs` : l'appui, le glissement, le relâchement (clic : zoom sur le point ; moins de
  20 pixels de glissement : dézoom) et la sortie du pointeur, qui lâche l'image.

## Pourquoi

- La molette déplace l'image zoomée et ne zoome pas, comme sur le web.
- « Réduire les animations » (`still`) pose les valeurs sans ressort.
