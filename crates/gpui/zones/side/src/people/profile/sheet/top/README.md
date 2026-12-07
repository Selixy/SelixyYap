# top

## Qui fait quoi

- `header.rs` : `top`, la bannière (recadrée sur toute la largeur) ou sa couleur, l'avatar avec sa
  décoration et son statut, puis la bulle. L'appelant donne la forme
  de l'en-tête (`HeaderShape`).
  La bannière animée suit la règle des médias : en continu, ou au survol quand la lecture des GIF
  est coupée ou les animations réduites ; le réglage des ornements animés ne la fige pas.
- `shape.rs` : `HeaderShape`, les mesures du panneau, de la carte et de la modale.
- `measure.rs` : `header_height` (144 px sans bulle) et `shown_status` (une présence inconnue
  s'affiche « hors ligne »).
- `bubble.rs` : `status_bubble`, la bulle du statut personnalisé à droite de l'avatar, à cheval sur la
  bannière, avec ses deux ronds de « pensée ».

## Pourquoi

Les mesures sont celles du CSS du client web (`.outer_rmCN9_` et ses pseudo-éléments) : bord gauche
109 px dans le panneau et 105 px dans la carte, émoji seul de 32 px, 16 px à côté d'un texte. Les
ronds sont posés avant le contenu, qui a son propre fond : leur moitié basse disparaît dessous,
comme sur le web.

Le panneau du MP relève 148 px d'en-tête avec une bulle et 144 px sans. La carte fait 138 px sans bulle
(avec bulle : non relevé). Le client web montre toujours une pastille sur une fiche,
grise et creuse pour une personne hors ligne.

Dans la modale : bannière de 140 px, avatar de 120 px à 32 px du bord et 80 px du haut, 220 px
d'en-tête. La place de la bulle y est estimée (145 px) : non relevée sur le web.
