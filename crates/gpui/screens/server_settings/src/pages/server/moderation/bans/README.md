# bans

La page des bannissements et son dialogue.

## Qui fait quoi

- `page.rs` : `bans_page`, le titre et son texte (« Configuration de Sécurité » y est un lien vers cette page), la liste virtuelle (`uniform_list`), l'état vide (marteau, dans un cadre ; titre et texte estompés, texte sur 300 px) et le pager.
- `row.rs` : un bannissement.
- `fields.rs` : le champ de recherche (`ban_fields`) et sa ligne (`search` : champ à loupe, bouton « Rechercher » à la hauteur du champ).
- `dialog.rs` : le dialogue d'un bannissement, avec la levée.
