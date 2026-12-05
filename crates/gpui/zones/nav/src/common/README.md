# common

Le partagé entre le rail et la barre latérale.

## Qui fait quoi

- `rows.rs` : `Rows`, les lignes d'une liste virtualisée et sa position de défilement.
- `menu/` : le menu du clic droit.
- `profile/` : le menu des ronds de la bannière d'un profil (ami, demande envoyée, « Plus ») : un ami ou une demande offre une seule entrée, « Plus » ouvre le menu de la personne.
- `sizes.rs` : les largeurs de la liste et du panneau du compte (déduites de la largeur de la barre latérale, `resize/`), l'écart des lignes et la place du panneau
  du compte (`panel_reserve` y ajoute le panneau « Voix connectée »). `list_viewport` est la fenêtre de défilement d'une liste : elle s'arrête 16 px sous le haut du panneau du compte (`margin-bottom: hauteur du panneau + 8 px - 16 px` du client web), les lignes ne dépassent donc jamais autour du panneau ; `LIST_BOTTOM_PADDING` garde la dernière ligne au-dessus du panneau.
