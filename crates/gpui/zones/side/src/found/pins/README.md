# pins

Les messages épinglés de la conversation, dans un popout sous l'en-tête. Échap et un clic hors de
l'en-tête envoient `ShowPins(false)` ; le saut le ferme puis montre le message. Le clic droit sur un message
n'y ouvre pas de menu, et le popout se retire sous un profil complet.

## Qui fait quoi

- `pinned.rs` : `Pinned`, sa place à l'écran (`set_top` dit ce qui est au-dessus de l'en-tête), le clavier, et `ShowPins` à `ChatEvent::Pins`.
- `view.rs` : le popout, son attente, sa liste vide, son échec et ses messages.
