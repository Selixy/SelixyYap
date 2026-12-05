# bans

La page des bannissements et son dialogue.

## Qui fait quoi

- `page.rs` : `bans_page`, la recherche (loupe, champ, bouton « Rechercher » à la hauteur du champ), la liste virtuelle (`uniform_list`), l'état vide (marteau, dans un cadre) et le pager.
- `row.rs` : un bannissement.
- `fields.rs` : le champ de recherche (`ban_fields`).
- `dialog.rs` : le dialogue d'un bannissement, avec la levée.
