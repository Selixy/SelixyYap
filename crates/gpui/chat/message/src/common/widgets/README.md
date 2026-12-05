# widgets

## Qui fait quoi

- `boxes.rs` : lignes, colonnes, panneaux, identifiant d'un auteur.
- `picture.rs` : images de `ChatContext::pictures`, aperçus des pièces jointes, émojis.
- `press.rs` : éléments cliquables qui émettent un `ChatEvent` (inertes en `Surface::Preview`), clic et
  cache de spoiler d'une pièce jointe.
