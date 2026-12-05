# theme

Les couleurs et les mesures de la fenêtre GPUI.

## Qui fait quoi

- `theme.rs` : le thème choisi (`set_theme`), le dégradé du thème client actif (`set_backdrop`,
  `backdrop_gradient`) et le thème montré (`theme`) : le thème choisi sur lequel
  `selixyyap_theme::backdrop::over` applique le dégradé, calculé une fois à chaque changement.
- `scope.rs` : `standard_light` et `standard_dark` (les thèmes clair et sombre de Discord) et `scoped_theme`, qui pose un thème le temps de construire une zone (la fiche d'un profil clair) ; `theme` le rend tant que la garde `ThemeScope` vit. Ne vaut que pour ce qui se construit pendant ce temps.
- `color/` : les couleurs du thème en couleurs GPUI et les encres propres au client web (son `README.md`).
- `ground/` : les fonds par niveau du client web. `Level` nomme les niveaux et leur repli sans thème
  client (`surface`) : `Higher` est le cadre de l'application (rail, barre de titre), `High` les listes de
  messages privés et de salons, `Lower` les en-têtes, `Low` la recherche de l'en-tête et la liste des membres,
  `Chat` le chat, `Highest` le panneau de compte et la zone de saisie. `ground(cx, level, fallback)`
  rend le conteneur d'une zone : sans thème client le fond `fallback`, avec un thème client une couche qui
  peint le dégradé fixé à la fenêtre sous l'opacité du niveau, mélangée en sRGB comme CSS, une seule fois par
  niveau ; `rounded_ground` y ajoute les coins arrondis du conteneur et `framed_ground` étend la couche sous
  les bordures du conteneur (`[haut, droite, bas, gauche]`), comme `background-clip: border-box`. La peinture
  porte sur les bornes de la zone : angle et arrêts sont recalculés (ligne CSS de
  `selixyyap_theme::backdrop::css`) pour que le shader de GPUI retrouve le dégradé fixé à la fenêtre (un fond
  opaque : les niveaux imbriqués se remplacent, ils ne s'additionnent pas). `gradient_layers` peint un dégradé
  seul (aperçus). `Chosen` garde le thème, le thème montré, le thème « plat » (`plain_theme` : les surfaces
  du thème mélangées à la couleur de base, pour les pages qui ne montrent pas le dégradé : réglages, boutons
  ronds) et les peintures ; `input_ground` est le champ de recherche (niveau `Low`, repli : le noir de
  `--input-background-default` sur le chat) ; `pressed_wash` est le gris `--control-secondary-background-active`
  de l'onglet choisi. `base_theme` rend le thème choisi, sans le dégradé ; `strong_text` rend l'encre des
  titres (`--text-strong`) ; `sheet_ground` rend le fond d'une fiche de profil sans thème de profil
  (`theme-darker` de Discord : le fond `panel` du thème sombre mêlé à la couleur de base du dégradé, le fond
  `panel` sans thème client).
  `bottom_fade(cx, level, fallback)` est le fondu du client web (`mask: linear-gradient(180deg, #000, transparent) bottom / 100% 16px`, relevé sur le rail des serveurs et sur le défilement des messages) : une bande de `SCROLL_FADE_HEIGHT` (16 px), posée en bas d'une zone `relative`, qui repeint le fond du niveau avec une opacité qui monte de 0 à 1 (une rangée d'un pixel par palier, `Paint::paint_faded` sous un thème dégradé, un dégradé vertical sinon), dessinée à chaque rendu de la zone, sans animation.
- `metrics.rs` : les mesures reprises des classes du client Discord.
