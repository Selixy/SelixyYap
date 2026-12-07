# card

Les composants des applications. Les boutons de lien émettent `ChatEvent::Url` ; les autres
boutons et les menus s'affichent sans agir.

## Qui fait quoi

- `frame.rs` : le cadre et sa barre de couleur.
- `rows.rs` : texte et ce qui l'accompagne, médias, séparateurs, boutons, menus.
- `button.rs` : un bouton selon son style ; l'émoji du bouton se dessine en image (Twemoji ou émoji du serveur), puis le libellé, puis l'icône de lien externe de Discord pour un bouton de lien.
