# discord-web

Captures de référence du client web officiel de Discord, à comparer aux captures de la fenêtre
(`scripts/ui-session`).

## Qui

- `index.js` : l'entrée, choisit la commande.
- `host/` : la machine où tourne le navigateur de référence (démarrage, tunnel, arrêt).
- `session/` : le protocole de débogage de Chromium (socket, un onglet par nom).
- `steps/` : les étapes jouées dans un onglet (navigation, souris, clavier, captures).
- `common/` : les réglages et les attentes, partagés par les trois.
- `package.json` : déclare les modules ES et les chemins `#common`, `#host`, `#session`, `#steps`.

## Comment

```
.tools/discord-web/index.js up
.tools/discord-web/index.js run NOM 'ÉTAPE' 'ÉTAPE' ...
.tools/discord-web/index.js stop
```

- `up` démarre un Chromium sans affichage (`--headless=new`, 1280×800, en français) avec son
  propre profil, et attend que son port de débogage réponde ici. `run` l'appelle de lui-même.
- `run NOM` joue les étapes, dans l'ordre, dans l'onglet `NOM` (créé au premier appel sur
  `https://discord.com/channels/@me`, gardé ensuite) ; la première erreur arrête la suite.
  Un nom par agent ou par chantier : les onglets tournent côte à côte.
- `stop` ferme le navigateur, le tunnel et oublie les onglets.

Étapes :

| Étape | Effet |
|---|---|
| `nav URL` | ouvre l'adresse |
| `wait MS` | attend |
| `viewport L H` | change la taille de la page |
| `eval JS` | évalue dans la page et affiche le résultat en JSON (`getComputedStyle`, `getBoundingClientRect`, `scrollTop`) |
| `click X Y`, `rclick X Y`, `move X Y` | souris, en coordonnées de page |
| `clicktext TEXTE`, `hovertext TEXTE` | clique ou survole l'élément qui porte ce texte ou cet `aria-label` |
| `clicknav TEXTE` | clique l'entrée d'une liste de navigation par `el.click()` |
| `key NOM`, `ctrlkey LETTRE`, `typetext TEXTE` | clavier (`Escape`, `Enter`, `Tab`, `ArrowDown`, `ArrowUp`) |
| `shot NOM` | enregistre `NOM.png` |
| `snap NOM` | enregistre `NOM.png` et `NOM.json` (rectangle et style calculé de chaque élément visible) |
| `menu NOM` | enregistre `NOM.menu.json` : les entrées du menu ouvert, dans l'ordre (identifiant du web, libellé, icône, séparateurs, case, sous-menu) |
| `lang CODE` | enregistre `CODE.lang.json` : tous les messages de la langue (`fr`, `en-US`…), tels que le client web les charge |
| `token` | connecte le profil avec le jeton de `DISCORD_WEB_TOKEN` : le range au chargement de l'accueil, avant que le client web démarre, et attend 15 secondes |

Les captures vont dans `.tools/cache/discord-web/NOM/`, ignoré par git : elles montrent des
conversations.

Réglages, dans `.env/paths.env` à la racine du dépôt (ignoré par git, propre au poste) :

| Clé | Rôle | Sans elle |
|---|---|---|
| `DISCORD_WEB_HOST` | machine qui fait tourner Chromium, jointe par ssh | Chromium tourne sur ce poste |
| `DISCORD_WEB_LINK` | interface réseau dont la présence dit que l'hôte se joint en direct | toujours en direct |
| `DISCORD_WEB_JUMP` | rebond ssh quand cette interface est absente | pas de rebond |
| `DISCORD_WEB_PROFILE` | dossier du profil Chromium, sur la machine qui le fait tourner | `.tools/cache/discord-web/profile` |
| `DISCORD_WEB_PORT` | port de débogage | 9333 |
| `DISCORD_WEB_BROWSER` | commande du navigateur | `chromium` |

À savoir :

- Vérifier le titre ou l'adresse de la page avant de relever un écran (`eval location.href`) :
  un clic par coordonnées peut tomber à côté, `clicktext` et `clicknav` visent l'élément.
- La molette simulée reste sans réponse : faire défiler par `eval` sur `scrollTop`.
- Rien ne s'essaie sur le compte (envoyer, réagir, créer, bloquer) : on regarde et on mesure.

## Pourquoi

- Chaque écran de la fenêtre se vérifie à côté du même écran du client web de Discord.
- Le navigateur de référence a son propre profil et tourne sans affichage : ni extension ni
  fenêtre dans la session de travail.
- Sur le portable, rien de lourd ne tourne : Chromium tourne sur le PC fixe, son port est
  ramené par un tunnel.
