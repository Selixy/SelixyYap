# view

La vue assemblée : l'en-tête sur toute la largeur, puis la timeline et le composeur à côté des
panneaux reçus par `set_beside`, et les surfaces posées au-dessus.

## Qui fait quoi

- `view.rs` : `Conversation`.
- `event.rs` : `ConversationEvent`, ce que la fenêtre peut écouter.
- `wiring.rs` : ce qui relie le composeur, le menu d'un message et le sélecteur.

## Comment

L'en-tête et la timeline sont des vues mises en cache : elles ne se redessinent que lorsqu'elles
se notifient.
