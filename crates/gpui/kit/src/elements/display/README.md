# display

Les éléments qui montrent un état.

## Qui fait quoi

- `badge.rs` : `Badge`, la pastille numérique ; le libellé vient de l'appelant, vide elle ne montre rien, `ring` l'entoure de la couleur du fond.
- `keycap.rs` : `keycap`, une touche de clavier (bordure, fond léger, rayon et marges du client web) ; le contenu, texte ou icône, vient de l'appelant.
- `separator.rs` : `Separator`, un trait horizontal ou vertical.
- `spinner/` : `Spinner`, l'indicateur de chargement.
