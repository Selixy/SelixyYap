# page

La page des autocollants et sa frise.

## Qui fait quoi

- `view.rs` : `sticker_page`, le titre, l'explication (absente tant que le serveur n'a pas de boost, comme sur le web), le bandeau et un pas de frise par carte.
- `card.rs` : une carte de niveau : titre, emplacements, « Uploader un autocollant » à droite, puis les autocollants et les emplacements vides.
- `rail.rs` : le point et le filet à gauche d'un pas, roses jusqu'au niveau atteint.

La carte déborde de la colonne (654 px) comme sur le web, pour tenir cinq emplacements. L'image des emplacements vides est de Discord et n'est pas copiée.
