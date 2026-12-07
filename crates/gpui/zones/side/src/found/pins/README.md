# pins

Les messages épinglés de la conversation, dans un popout sous l'en-tête. Échap et un clic hors de
l'en-tête envoient `ShowPins(false)` ; le saut le ferme puis montre le message. Le clic droit sur un message
n'y ouvre pas de menu, et le popout se retire sous un profil complet.

## Qui fait quoi

- `pinned.rs` : `Pinned`, sa place à l'écran (`set_place` : ce qui est au-dessus de l'en-tête et le coin du bouton des épinglés), le clavier, et `ShowPins` à `ChatEvent::Pins`.
- `picture.rs` : l'illustration de la liste vide (`crates/common/assets/illustrations/no-pins.svg`), dessinée une fois en BGRA non prémultiplié, le format qu'attend `RenderImage` : `ImageFormat::Svg` de GPUI la rendrait aux couleurs inversées et à l'échelle 1.
- `empty.rs` : la liste vide, comme Discord : son illustration, son texte sur deux lignes et, dans un salon, le « Conseil de pro ».
- `view.rs` : le popout, son attente, sa liste vide, son échec et ses messages.
