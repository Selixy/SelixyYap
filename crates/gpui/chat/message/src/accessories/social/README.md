# social

## Qui fait quoi

- `poll/` : sondages ; une réponse émet `ChatEvent::Vote`.
- `thread.rs` : la barre du fil ; un clic émet `ChatEvent::Thread`.
- `reactions.rs` : les réactions ; un clic émet `ChatEvent::React`. Le survol d'une pastille émet `ChatEvent::HoverReaction` : la session attend 500 ms avant d'ouvrir l'infobulle (le cœur charge alors les personnes) et 200 ms avant de la fermer. L'infobulle, tirée de `ChatContext::hover`, se pose 8 px au-dessus de la pastille, centrée : emoji de 48 px, texte de 14 px à 12 px de lui, sans gras, comme le client web. Elle se survole sans se fermer, et un clic dessus ouvre la fenêtre « Réactions » sur cet emoji (`ChatEvent::ShowReactions`). Le bouton « Ajouter une réaction » qui suit les pastilles s'éclaire au survol et montre aussitôt son infobulle (`HoverTip` du kit).
