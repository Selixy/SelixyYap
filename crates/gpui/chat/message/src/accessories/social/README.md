# social

## Qui fait quoi

- `poll/` : sondages ; une réponse émet `ChatEvent::Vote`.
- `thread.rs` : la barre du fil ; un clic émet `ChatEvent::Thread`.
- `reactions.rs` : les réactions ; un clic émet `ChatEvent::React`. Le survol émet `ChatEvent::HoverReaction` (le cœur charge les personnes) et affiche l'infobulle depuis `ChatContext::hover`.
