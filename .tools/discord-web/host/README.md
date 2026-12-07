# host

La machine où tourne le navigateur de référence.

- `up.js` : `up` s'assure que le port de débogage répond ici (sinon démarre le navigateur et,
  avec un hôte, le tunnel) ; `stop` ferme le navigateur, le tunnel et oublie les onglets.
- `browser.js` : démarre Chromium sans affichage, ici ou sur l'hôte par ssh, et le ferme par
  `Browser.close`.
- `tunnel.js` : les arguments ssh vers l'hôte (rebond quand l'interface directe est absente)
  et le tunnel du port, dont le PID est gardé dans `.tools/cache/discord-web/tunnel.pid`.
- `reach.js` : dit si le port répond, et attend qu'il réponde.
- `index.js` : réexporte `up` et `stop`.
