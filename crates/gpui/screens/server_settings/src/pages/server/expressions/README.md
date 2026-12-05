# expressions

Les sections Emojis et Autocollants des réglages d'un serveur.

## Qui fait quoi

- `emoji/` : la page Emojis (liste virtuelle, téléversement, renommage, suppression, emplacements restants).
- `sticker/` : la page Autocollants (les quatre cartes de boost, création, modification, suppression).
- `screen.rs` : `expression_dialog` et `expression_fields`, l'aiguillage vers ces deux pages pour le cadre.
- `shared.rs` : ce que les deux pages partagent (texte des emplacements, scène des aperçus, image animée par `moving`, aperçu d'un fichier choisi).

Les images animées passent par `moving` et `Pictures::get_moving` : un minuteur à l'échéance de l'image suivante, aucune boucle à 60 images par seconde.
