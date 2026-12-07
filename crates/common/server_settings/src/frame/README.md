# frame

Le cadre des réglages d'un serveur.

## Qui fait quoi

- `nav.rs` : `NavRow`, `nav_rows` et `nav_rows_where` (la navigation d'un serveur, filtrable par ligne).
- `label.rs` : `section_label` et le titre du groupe d'une section.
- `cancel.rs` : `server_cancel` et `channel_cancel`, ce qu'Échap referme.

`NavRow::AppDirectory` précède la modération, sous le titre « Applications », quand la page de sécurité est offerte
(droit de gérer le serveur). Il ouvre le répertoire d'applications de Discord dans le navigateur, faute de page de
ce répertoire dans l'application.
