# page

Des fonctions écrites ici et exécutées dans la page du client web : elles n'ont accès qu'à
leurs arguments, à la page et à `ownText`.

- `expression.js` : `inPage(fonction, ...arguments)` rend l'expression à évaluer.
- `find.js` : `ownText` (le texte propre d'un élément), `center` (le centre de l'élément qui
  porte un texte ou un `aria-label`), `pressInNav` (clique une entrée de navigation).
- `survey/` : les relevés de la page.
- `token.js` : `storeToken` range le jeton du compte là où le client web le lit à son
  démarrage, dans une page de son origine seulement ; l'étape `token` l'inscrit comme script
  de début de document le temps d'un chargement.
- `index.js` : réexporte le tout.
