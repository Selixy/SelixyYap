# picker

Le sélecteur en popout : les onglets GIF, Emoji et Autocollants au-dessus du champ de
recherche depuis le composeur, les emojis seuls pour une réaction. La grille vient de
`selixyyap-expressions`.

## Qui fait quoi

- `state/` : `Picker`, ouvrir, fermer, chercher, choisir.
- `pictures/` : les images tenues tant qu'elles se voient.
- `view/` : le cadre, les onglets, la recherche, la colonne des sections et le pied.
- `tabs/` : les tuiles de chaque onglet.

## Comment

Seules les tuiles proches de la partie visible sont construites, et seules leurs images sont
demandées au cœur ; une image qui ne se voit plus est libérée, toutes à la fermeture.
Choisir un emoji l'écrit au curseur ou ajoute la réaction ; un GIF ou un autocollant part
aussitôt, Maj et un clic écrivent l'adresse du GIF dans le champ.
