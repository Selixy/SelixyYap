# frame

L'entrée de la page « Rôles ».

## Qui fait quoi

- `page.rs` : `roles_page` (liste ou éditeur), `roles_bare` (l'éditeur ouvert : mise en page nue, il pose sa propre colonne de rôles), `roles_dialogs`.
- `fields.rs` : les clés des champs, `roles_fields` (les champs voulus selon l'écran) et `send_role`.
- `typed.rs` : ce que fait la saisie dans les champs de recherche et de nom.
- `confirm.rs` : la question de « Supprimer le rôle » et de « Retirer le membre ».
