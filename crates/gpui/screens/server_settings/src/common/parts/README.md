# parts

## Qui fait quoi

- `images.rs` : l'avatar, l'image d'une adresse et l'image tout juste choisie, avec la taille d'icône des cartes.
- `reveal.rs` : `reveal`, enveloppe un bouton invisible qui n'apparaît qu'au survol de son groupe.
- `pick.rs` : `ServerSettings::pick`, la fenêtre de choix d'un fichier image, qui envoie `PickServerPicture`.
- `text/` : la typographie des pages (titre, description, intitulé, section) et `Page`, qui sépare ses sections par un trait.
