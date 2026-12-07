# session

Le protocole de débogage de Chromium.

- `socket.js` : `connect(url)` ouvre une socket et rend `send(méthode, paramètres)`,
  `evaluate(expression)` et `close()` ; une erreur du navigateur ou de la page lève une erreur.
- `tab.js` : `tab(nom)` rend l'adresse de la socket de l'onglet du nom, créé au besoin et
  attendu 12 secondes le temps que le client web charge ; son identifiant est gardé dans
  `.tools/cache/discord-web/tab-NOM`. `forgetTabs()` oublie ces identifiants.
- `index.js` : réexporte `connect`, `tab` et `forgetTabs`.
