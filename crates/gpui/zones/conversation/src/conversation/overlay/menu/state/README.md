# state

## Qui fait quoi

- `menu.rs` : `MessageMenu`, ouvrir, fermer et suivre la session.
- `act.rs` : ce que fait une ligne ou une réaction choisie ; `AddReaction` demande le
  sélecteur. « Copier le texte » prend `ChatMessage::source`, sinon le corps.
- `choices/` : ce que le message ouvert permet.
