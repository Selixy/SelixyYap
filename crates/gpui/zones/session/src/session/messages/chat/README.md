# chat

Ce que la session donne aux messages et ce qu'elle fait de leurs événements.

- `events.rs` : `Session::chat` (le `ChatContext`) et l'aiguillage des `ChatEvent`.
- `poll.rs` : le sondage. Cocher une réponse ou montrer les résultats ne change que la
  fenêtre ; seuls « Voter » et « Supprimer le vote » envoient une requête à Discord.
- `starred.rs` : les adresses des GIF en favori, pour que l'étoile d'un message dise son état.
  Elles sont refaites quand l'état change, pas à chaque dessin.
