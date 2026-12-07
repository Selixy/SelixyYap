# nav_item

`NavItem`, la ligne de la colonne de navigation d'une fenêtre de réglages : icône, libellé qui passe à la ligne, état actif. `NavSub` est sa sous-ligne. `NavRail` range une liste de `NavSub` sous un trait vertical de 2 px, avec un repère de 20 px sur la sous-ligne active, comme le client web.

## Pourquoi

Les mesures sont celles du client web de Discord : 36 px de haut au moins, 8 px de marge, 8 px de rayon, libellé de 16 px sur 20. Une sous-ligne a la hauteur de son texte plus 8 px dessus et dessous (`ROW_PAD`) : 36 px sur une ligne, 56 px sur deux (« Raccourcis clavier personnalisés » dans Système), comme les 16 px d'écart entre les `item_8qMUr2` du web. Sur le client web le trait ne couvre que le texte des sous-lignes, pas leurs marges : `NavRail` pose dans chaque sous-ligne un morceau de trait, coupé de 8 px en haut de la première et en bas de la dernière, et le repère de la sous-ligne active couvre son texte (40 px sur deux lignes). Aucune hauteur fixe n'entre dans le calcul. La variante dangereuse (`danger`, la Déconnexion des réglages utilisateur) a son icône et son libellé en `danger_text_color`, le `--text-feedback-critical` du web (#f89797 en thème sombre).
