# sync

## Qui fait quoi

- `rows.rs` : la mise à jour de la liste quand l'état du cœur change, et la rangée du haut
  gardée en place quand des rangées changent, arrivent ou partent.
- `follow.rs` : les sauts demandés par le cœur (message visé, premier non lu). Le message
  visé reçoit `flash` (le numéro du saut) pendant 2,6 s. Un saut lancé depuis l'aperçu
  d'une réponse garde la réponse dans `return_to`, que la pastille « Tu visualises une
  réponse. » rouvre ; tout autre saut l'oublie.
- `settle.rs` : pose le message visé comme le client web (`scrollToMessage`, orientation
  `middle`) : centré dans la vue, 8 px plus bas, son haut jamais à moins de 16 px du haut de
  la vue. Le centrage porte sur le message seul : la bande de chargement, le séparateur de
  jour ou de nouveaux messages et l'espace de groupe au-dessus, la bande en dessous, ne
  comptent pas. `settle`, appelé à chaque rendu, tient cette place (`Anchor`) tant qu'on ne
  fait pas défiler : une image qui finit de charger au-dessus ne déplace pas le message.
- `spring.rs` : le ressort du défileur de Discord (tension 200, friction 35, masse 2, pas de
  1/240 s, arrêt dès qu'il passe la cible). Un saut vers un message déjà chargé glisse
  jusqu'à lui image par image ; il n'en demande plus une fois arrivé.

## Comment

Le glissé avance d'un rendu à l'autre : `settle` mesure ce qui reste à parcourir, le ressort
dit ce qui doit rester après ce pas, la liste défile de la différence, puis une image suivante
est demandée. Si le message ou une rangée entre lui et le haut de la vue n'a jamais été
mesuré, la distance est inconnue : le saut se fait d'un coup, comme pour un message qu'il a
fallu charger.
