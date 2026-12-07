# select

## Qui fait quoi

- `cursor.rs` : la place du curseur et la sélection.
- `motion.rs` : `TextMotion`, et l'endroit où chaque déplacement mène ; les lignes montrées viennent du dernier dessin.
- `boundaries.rs` : les limites des caractères et des mots.
- `emoji.rs` : un émoji personnalisé (`<:nom:id>`), montré en image, se passe et s'efface d'un seul pas.
