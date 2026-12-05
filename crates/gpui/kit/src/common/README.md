# common

Ce que partagent la mise en page et les éléments.

## Qui fait quoi

- `icon/` : les icônes et la source d'assets GPUI.
- `event/` : les types des fonctions appelées sur un évènement, et `dwell`, qui appelle une fonction quand le pointeur est resté `HOVER_DWELL` (150 ms) sur un même endroit : un seul endroit attend à la fois, en repartir annule l'attente.
- `text/` : la casse des mots affichés.
- `font/` : la police de l'interface. `install_fonts` charge les fichiers `ttf` et `otf` du dossier
  `fonts/` du dossier de données (gg sans, extraite par `.tools/extract-fonts` : la police de
  Discord ne se redistribue pas, elle n'est pas dans le dépôt) ; `interface_font` rend « gg sans »
  s'ils sont chargés, la police système sinon.
