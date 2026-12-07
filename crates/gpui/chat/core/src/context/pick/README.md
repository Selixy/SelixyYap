# pick

Le choix d'un sondage avant son envoi, gardé dans la fenêtre seulement, comme le client web.

## Qui fait quoi

- `choice.rs` : `PollPick`, les réponses cochées et « Afficher les résultats ». Un second clic
  décoche ; à choix unique une réponse remplace l'autre ; montrer ou cacher les résultats
  oublie le choix. `sent` marque un vote envoyé depuis la fenêtre : ses barres grandissent alors
  depuis zéro en 1200 ms (module 119591, `shouldAnimate`).
- `stage.rs` : `PollStage`, l'état de la carte (choix, résultats consultés, voté, terminé).
- `tests.rs` : ces règles.
- `redraw.rs` : les évènements de sondage qui redessinent le message (tests).
