# poll

La carte d'un sondage, d'après le client web de Discord (`container`, 472 px au plus).

## Qui fait quoi

- `card.rs` : la question, la consigne tant qu'il n'est pas terminé, les réponses, le pied.
- `view.rs` : l'état dessiné (choix local, étape, total), le pourcentage arrondi par réponse
  (sans correction à 100, comme le web) et l'encre de la réponse.
- `answer/` : une réponse.
- `footer/` : le pied.

Dans un résultat de recherche (`Surface::Search`), rien ne se vote ni ne s'ouvre : pas de
consigne ni de boutons, et « Consulte le message original pour interagir » tant qu'il est
ouvert (module 951727 du client web, `isInteractive`). Non observé à l'écran.
