# fit

Les éléments qui s'adaptent à la place qu'on leur laisse.

## Qui fait quoi

- `line.rs` : `Line`, un texte et ses parties en gras, que `FitText` et `RoundText` mettent en
  forme de la même façon.
- `round/` : `RoundText`, une ligne de texte dont la largeur est arrondie au pixel le plus
  proche, pour les libellés du `Menu` (voir son `README.md`).
- `text.rs` : `FitText`, une ligne de texte avec des mots en gras. Elle montre `words` tant que
  sa largeur plus la réserve tient dans la place offerte ; sinon elle montre `fallback`, en entier,
  sans la tronquer. C'est la règle du client web de Discord pour la ligne « écrit… »
  (`scrollWidth + 56 > largeur du conteneur`).
