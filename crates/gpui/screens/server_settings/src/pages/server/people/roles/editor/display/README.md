# display

L'onglet Affichage d'un rôle.

## Qui fait quoi

- `page.rs` : `role_display`, le nom (obligatoire, astérisque rouge), un filet, la couleur (obligatoire), l'icône et les deux options. La section « Style de rôle » du web (solide, dégradé, holographique, et l'encart « Débloquer avec le boost ») manque : le cœur n'a pas les styles de rôle et l'encart montre des illustrations de Discord.
- `colours/` : le sélecteur de couleur (voir son README).
- `icon.rs` : l'aperçu, « Choisir une image », « Retirer l'icône » et l'emoji.
- `typing.rs` : la saisie et la validation du champ hexadécimal et du champ emoji (`Local::hex`, `Local::emoji`).
