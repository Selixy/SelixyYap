# view

La vue assemblée : l'en-tête sur toute la largeur, puis la timeline et le composeur à côté des
panneaux reçus par `set_beside`, et les surfaces posées au-dessus.

## Qui fait quoi

- `view.rs` : `Conversation`.
- `event.rs` : `ConversationEvent`, ce que la fenêtre peut écouter.
- `wiring.rs` : ce qui relie le composeur, le menu d'un message et le sélecteur. Le sélecteur
  du composeur s'ouvre 24 px à gauche et 9 px au-dessus du coin de la rangée de boutons : il
  tombe sur les 485, 240 du web.

## Comment

L'en-tête et la timeline sont des vues mises en cache : elles ne se redessinent que lorsqu'elles
se notifient.
