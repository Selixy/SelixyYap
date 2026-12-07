# common

## Qui fait quoi

- `feed/` : les messages d'une liste et leur dessin.
- `frame.rs` : l'en-tête d'un popout (icône et titre), la note d'une liste vide ou en échec (`loud` : le texte en 16 px medium à la couleur du texte, comme l'état vide des épinglés du client web), l'attente, et `tip`, le pied « Conseil de pro » d'une liste vide (fond `button_default`, titre vert `positive_text_color`).
- `jump.rs` : `jumping`, le contexte des messages dont le saut suit la règle de leur liste.
- `send.rs` : `send`, le clic qui envoie une action à la session.
