# files

Les fichiers et les images collés ou déposés dans la saisie.

## Qui fait quoi

- `drops.rs` : `FileDrops`, ce que les deux cibles partagent, et la modale d'un dépôt refusé.
- `take.rs` : un collage (les fichiers ou l'image du presse-papiers, lus hors du fil de la fenêtre,
  sinon le collage reprend son cours) et un dépôt.
- `target.rs` : `file_target`, qui entoure la conversation, ou le fil à côté, pour recevoir les deux.
  Le collage va au fil à côté quand le focus est dedans.
