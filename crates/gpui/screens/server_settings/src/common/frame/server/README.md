# frame

Le cadre des réglages d'un serveur : navigation, page ouverte, erreurs et barre des changements.

## Qui fait quoi

- `screen.rs` : `server_screen`, le cadre à deux volets avec la page de la section ouverte, les erreurs et la barre des changements non enregistrés ; la fermeture valide le renommage d'emoji en cours.
- `nav.rs` : la navigation, bâtie sur `nav_rows` du crate partagé ; le renommage d'emoji en cours est validé au changement de section.
- `fields.rs` : `server_fields`, les champs de texte que demande la page ouverte.
