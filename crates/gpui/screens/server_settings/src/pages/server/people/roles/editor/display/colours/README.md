# colours

Le sélecteur de couleur d'un rôle, mesuré sur le client web.

## Qui fait quoi

- `picker.rs` : `role_colours`, dans l'ordre du web : la couleur par défaut (66 × 50), la couleur personnalisée (66 × 50), puis les vingt pastilles de 20 px en deux rangées, espacées de 10 px.
- `swatches.rs` : une pastille (rayon 8 px, coche blanche quand elle est choisie) et les rangées de pastilles.
- `custom.rs` : la pastille personnalisée : vide avec un bord blanc à 8 % et un crayon de 14 px en haut à droite, ou pleine de la couleur quand elle est choisie. Un clic ouvre une petite fenêtre avec le champ hexadécimal.

## Pourquoi

Sur le web, la pastille personnalisée ouvre un sélecteur complet (carré de saturation, teinte, champ hexadécimal). Seul le champ hexadécimal existe ici ; le carré et la teinte sont à faire. L'emplacement de la fenêtre ouverte vit dans `Local::colour_at`.
