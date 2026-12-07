# emoji

Les émojis : où ils sont dans un texte, et leurs images.

## Qui fait quoi

- `pack/` : le bloc des images Twemoji et leur recherche (`has`).
- `cache/` : les images décodées à la taille voulue (`image` pour Twemoji, `file_image` pour un fichier).
- `source/` : l'API des sources d'émojis et les sources de base.
- `tests/` : les tests de la recherche, avec une source factice.

## Pourquoi

Le client web de Discord dessine tous ses émojis de texte par images.
