# display

L'onglet Affichage d'un rôle.

## Qui fait quoi

- `page.rs` : `role_display`, le nom, la couleur, l'icône et les deux options.
- `colours.rs` : la couleur par défaut, les vingt pastilles, la couleur actuelle et le champ hexadécimal.
- `icon.rs` : l'aperçu, « Choisir une image », « Retirer l'icône » et l'emoji.
- `typing.rs` : la saisie et la validation du champ hexadécimal et du champ emoji (`Local::hex`, `Local::emoji`).
