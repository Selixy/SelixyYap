# shell

`Shell`, la vue de la fenêtre.

## Qui fait quoi

- `view.rs` : le dégradé du thème client sur toute la fenêtre, la barre de titre, puis l'écran de connexion, ou les zones (le bandeau d'avis passé à `Workspace::body`),
  les superpositions et l'écran « connexion » de `window/connecting/` par-dessus ; à la fermeture et à chaque changement de taille,
  `crate::system` est prévenu.
- `account.rs` : le passage de l'écran de connexion aux zones selon le compte, et le focus de la
  fenêtre transmis à la session. Les zones naissent à l'arrivée du compte et sont abandonnées avec
  lui. Pour ajouter un compte (`AppState::adding_account`), la page de connexion prend la place
  des zones, qui restent en mémoire, et le compte actif reste connecté.
- `theme.rs` : le thème client du compte suivi par la fenêtre : le dégradé de `Application::discord_gradient` va au thème du kit à
  chaque changement (au démarrage comme ensuite), et un thème standard changé depuis un autre appareil devient le thème local.
- `workspace.rs` : le rail, puis à sa droite le bandeau d'avis au-dessus de la barre latérale et de la conversation (comme la zone `notice` du client web), le panneau du compte posé sur le rail et la barre, la conversation
  avec les panneaux placés sous son en-tête, les cibles de fichiers autour de la conversation et du
  fil à côté, puis les superpositions : les messages épinglés, la carte d'une personne et le dépôt
  refusé.
