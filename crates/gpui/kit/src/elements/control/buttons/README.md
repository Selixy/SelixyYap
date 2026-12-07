# buttons

Les boutons, mesurés d'après les classes de Discord (`xs`, `sm`, `md`).

## Qui fait quoi

- `style.rs` : `ButtonKind` (primaire, secondaire, danger ; `Overlay`, blanc à texte noir, le bouton que le web pose sur un fond de boost), `ButtonSize` et leurs couleurs et mesures.
- `button/` : `Button`, le bouton à libellé.
- `icon_button/` : `IconButton`, le bouton d'une seule icône.
- `escape.rs` : `EscapeButton`, le rond de fermeture des couches plein écran, avec son libellé en dessous.
