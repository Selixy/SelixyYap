# emoji

Les émojis Unicode en images Twemoji.

## Qui fait quoi

- `pack/` : le bloc des images et leur recherche (`has`).
- `cache/` : les images décodées à la taille voulue (`image`).
- `split.rs` : `pieces`, le découpage d'un texte en mots, en émojis et en émojis personnalisés (`<:nom:id>`, `<a:nom:id>`) ; un émoji Unicode n'est retenu que si le bloc en a l'image.
- `tests.rs` : les tests du découpage.

## Comment

`pieces` essaie à chaque caractère non ASCII la plus longue séquence que Twemoji connaît (ZWJ, variantes, drapeaux, tons de peau, touches), puis avale un sélecteur de variante resté derrière.

## Pourquoi

Le client web de Discord dessine tous ses émojis de texte par images.
