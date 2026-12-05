# sticker

La page Autocollants.

## Qui fait quoi

- `page.rs` : `sticker_page`, le titre, l'explication, la frise des niveaux (un point et un filet à gauche de chaque carte) et les cartes de niveau (emplacements libres, boosts nécessaires).
- `banner.rs` : la bannière « Prends un coup de boost » et le résumé « Pas de boost de serveur », affichés tant que le serveur n'a pas de boost.
- `tile.rs` : une tuile d'autocollant (image animée, nom, auteur, modifier, supprimer) et la tuile « Téléverser un autocollant ».
- `dialog.rs` : la modale de création et de modification (aperçu, fichier, émoji associé, nom, description) et ses champs de texte.
