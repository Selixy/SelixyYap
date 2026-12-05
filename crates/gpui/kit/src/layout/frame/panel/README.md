# panel

`Panel` : une surface latérale d'une largeur donnée, avec en-tête, contenu (les enfants) et pied.

## Qui fait quoi

- `builder.rs` : le panneau, ses parties et son bord (`PanelEdge`).
- `slots.rs` : l'en-tête (`header`) et le pied (`footer`).
- `view.rs` : son dessin ; le fond est le niveau `Level` du panneau (`High`, celui des listes de messages privés et de salons, par défaut) peint par `ground`, ou la couleur donnée par `surface`.
