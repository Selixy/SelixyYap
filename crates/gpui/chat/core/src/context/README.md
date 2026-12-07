# context

Ce qu'un message reçoit pour se dessiner et ce qu'il renvoie.

## Qui fait quoi

- `context.rs` : `ChatContext`, `Density` et `Surface`.
- `event.rs` : `ChatEvent`, et `of_link` qui lit un lien du texte ;
  `changes_view` dit quels événements obligent la liste à refaire le contexte des messages
  qu'elle garde (spoiler révélé, GIF mis en favori, choix et résultats d'un sondage).
- `pick/` : le choix d'un sondage avant son envoi.
