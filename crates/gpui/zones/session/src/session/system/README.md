# system

Ce que la session donne au programme pour le système.

## Qui fait quoi

- `files.rs` : les fichiers collés ou déposés dans la saisie.
- `link.rs` : les liens Discord reçus par le programme, et l'avertissement « Quitter SelixyYap » avant d'ouvrir un lien masqué (texte affiché différent de la destination), qui n'ouvre le site que sur « Visiter le site ».
- `told.rs` : `SystemEvent`, les sons, les alertes et l'image copiée que le client demande ; sans abonné, ils se perdent.
- `window.rs` : le dossier de données, le runtime, le focus, la bascule du mode de la voix et la place de la fenêtre, gardée hors aperçu.
