# permissions

La page « Permissions » d'un salon ou d'une catégorie.

## Qui fait quoi

- `page.rs` : `permissions_page`, le titre, la synchronisation, le salon privé et la liste avec ses permissions. Toute la page défile, comme sur le web.
- `notice.rs` : l'état de synchronisation avec la catégorie.
- `private.rs` : la carte « Salon privé » : cadenas, interrupteur et explication.
- `list.rs` : la liste des rôles et membres qui ont une règle, le bouton d'ajout et, sous un trait, le lien d'aide sur les permissions. La marge à droite du lien le fait couper avant « permissions ? » comme le web : GPUI coupe aussi à une espace insécable.
- `rows.rs` : les permissions par groupe, chacune avec son choix refuser / neutre / autoriser, et le bouton de retrait.

Non portés, faute de donnée ou d'action dans le cœur : l'avertissement « tous les membres peuvent voir ce salon », le repli de « Permissions avancées », et la recherche de permissions.
