# layout

## Qui fait quoi

- `shape.rs` : `TextLayout`, les lignes mises en forme par GPUI, et `ViewState`, ce que le dernier dessin laisse au champ.
- `query.rs` : de la position dans le texte au point à l'écran, et l'inverse.
- `quads.rs` : les rectangles de la sélection et du curseur.
- `mask.rs` : le champ masqué d'un mot de passe (`TextInput::masked`, `set_masked`) : chaque caractère s'y dessine `•`, et les positions passent du texte au dessin et retour ; copier et couper n'y font rien.
