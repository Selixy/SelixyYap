# emoji

- `cells.rs` : les tuiles et les titres de section. La tuile de l'aperçu (survolée, sinon la
  première) a le fond `active` du thème, le voile à 20 % de `emojiItemSelected_` du web : sur le
  web, survoler une tuile la choisit, il n'y a pas d'autre fond de survol.
- `face.rs` : un emoji, la marque d'une section et l'aperçu du pied :
  l'emoji survolé, sinon le premier de la grille, comme Discord (`previewed`). L'étoile et
  l'horloge prennent la taille demandée, 24 px au plus : 24 px dans la colonne, 16 px dans un titre.
