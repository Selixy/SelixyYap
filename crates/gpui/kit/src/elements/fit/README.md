# fit

Les éléments qui s'adaptent à la place qu'on leur laisse.

## Qui fait quoi

- `text.rs` : `FitText`, une ligne de texte avec des mots en gras. Elle montre `words` tant que
  sa largeur plus la réserve tient dans la place offerte ; sinon elle montre `fallback`, en entier,
  sans la tronquer. C'est la règle du client web de Discord pour la ligne « écrit… »
  (`scrollWidth + 56 > largeur du conteneur`).
