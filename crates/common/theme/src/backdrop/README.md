# backdrop

Ce que Discord fait de son thème client, en données, pour la fenêtre.

## Qui fait quoi

- `color/` : `Rgba`, une couleur en canaux flottants avec ses conversions depuis et vers `Colour`, et `oklab_mix`, le mélange en OKLab de `color-mix`.
- `css/` : ce que le CSS de Discord calcule : `levels.rs` (opacités par niveau, sombre et clair, préréglage et dégradé de la personne) et `line.rs` (la ligne d'un `linear-gradient` : direction, longueur `|w·sin a| + |h·cos a|` et fraction d'un point de la fenêtre).
- `rules.rs` : les opacités et lavis communs (champ de saisie, contours, survol, sélection, boutons
  secondaires `--control-secondary-background-*`) et `solid`, la couleur d'un fond opaque posé sur
  le milieu du dégradé.
- `over.rs` : `neutral` mélange les surfaces du thème choisi avec la couleur de base du dégradé
  (`color-mix` en OKLab, part `base_amount`), mélange les bordures et les textes, et pose les lavis
  translucides : contours (`--border-subtle`), survol, sélection, champ de saisie, boutons secondaires
  (gris `WASH` sans mélange). `over` part de `neutral` et remplace rail, barre latérale, chat et panneau
  par la couleur opaque du niveau Discord (moyenne du dégradé sous l'opacité du niveau) : le rail et la
  barre de titre sont au niveau `higher` (`--background-gradient-app-frame`), les listes de messages privés
  et de salons au niveau `high`, le chat au niveau `chat`, le panneau de compte au niveau `highest`.

## Utilisation

La fenêtre GPUI appelle `over` pour les fonds peints sur le dégradé et `neutral` pour les pages qui
n'en montrent pas (réglages, fenêtres, cartes).
