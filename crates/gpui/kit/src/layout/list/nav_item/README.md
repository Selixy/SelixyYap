# nav_item

`NavItem`, la ligne de la colonne de navigation d'une fenêtre de réglages : icône, libellé qui passe à la ligne, état actif. `NavSub` est sa sous-ligne. `NavRail` range une liste de `NavSub` sous un trait vertical de 2 px, avec un repère de 20 px sur la sous-ligne active, comme le client web.

## Pourquoi

Les mesures sont celles du client web de Discord : 36 px de haut au moins, 8 px de marge, 8 px de rayon, libellé de 16 px sur 20. Le trait et le repère sont dessinés par `NavRail` et non par chaque ligne, car sur le client web le trait ne couvre que le texte des sous-lignes, pas leurs marges.
