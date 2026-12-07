# sticker

La page Autocollants.

## Qui fait quoi

- `page/` : `sticker_page`, le titre, la frise des niveaux et les cartes de niveau.
- `banner.rs` : la bannière « Prends un coup de boost » et le résumé « Pas de boost de serveur », affichés tant que le serveur n'a pas de boost. Le dégradé est celui du web ; ses cristaux sont une image de Discord, non copiée. « Booster le serveur » et « En savoir plus » ouvrent dans le navigateur la page « Boosts de serveur » du web : sa fenêtre de paiement et sa page de présentation ne sont pas reproduites (prix et emplacements absents du cœur, vidéo et illustrations de Discord).
- `tile.rs` : une tuile d'autocollant (image animée, nom, auteur, modifier, supprimer).
- `dialog.rs` : la modale de création et de modification (aperçu, fichier, émoji associé, nom, description) et ses champs de texte.
