# frame

Le cadre de la fenêtre quand elle dessine ses propres décorations.

## Qui fait quoi

- `title/` : `TitleBar`, la barre de titre.
- `resize.rs` : `resize_edges`, les bords et les coins qui redimensionnent la fenêtre, absents quand
  elle est agrandie, en plein écran, collée à un bord, ou décorée par le système.
