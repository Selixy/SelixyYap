# editor

L'éditeur d'un rôle.

## Qui fait quoi

- `layout/` : `role_editor`, la mise en page de l'éditeur comme sur le web (voir son README).
- `edit.rs` : `Edit`, ce que les onglets partagent (rôle, brouillon, règles, verrou).
- `display/` : l'onglet Affichage (nom, couleur, icône ou emoji, options).
- `permissions.rs` : l'onglet Permissions (recherche, effacer, interrupteurs par groupe).
