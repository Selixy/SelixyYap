# audit

La page « Journal d'audit ».

## Qui fait quoi

- `page.rs` : `audit_page`, le titre, les filtres et la liste virtuelle (`list`) avec son bouton « Charger plus ».
- `filters.rs` : les filtres par personne et par action (libellé au-dessus, 243 px).
- `entry/` : une entrée du journal (`row.rs`) et sa phrase (`words.rs`).
- `list.rs` : `AuditList`, l'état de la liste (ré-mesure quand les entrées changent, charge la suite près de la fin).
