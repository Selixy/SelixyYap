# permissions

La page « Permissions » d'un salon ou d'une catégorie.

## Qui fait quoi

- `page.rs` : `permissions_page`, le titre, la synchronisation, le salon privé et la liste avec ses permissions.
- `notice.rs` : l'état de synchronisation avec la catégorie et l'interrupteur « privé ».
- `list.rs` : la liste des rôles et membres qui ont une règle, et le bouton d'ajout.
- `rows.rs` : les permissions par groupe, chacune avec son choix refuser / neutre / autoriser, et le bouton de retrait.
