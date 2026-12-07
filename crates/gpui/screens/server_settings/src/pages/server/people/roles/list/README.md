# list

La liste des rôles.

## Qui fait quoi

- `page.rs` : `roles_list`, le titre, la carte @everyone, la recherche, « Créer un rôle », la note avec le lien « Besoin d'aide avec les permissions ? » et le tableau ; `blank` quand le serveur n'a aucun rôle.
- `everyone.rs` : `everyone_card`, la carte « Permissions par défaut » qui ouvre le rôle @everyone.
- `table/` : le tableau des rôles (voir son README).

## Comment

Les blocs de la page sont espacés de 32 px, comme sur le web : en-tête et carte @everyone (16 px entre eux), recherche et note (8 px), tableau.
