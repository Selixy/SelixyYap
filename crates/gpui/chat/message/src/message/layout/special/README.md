# special

## Qui fait quoi

- `system.rs` : message système, un signe dans la marge puis la phrase de
  `selixyyap_markdown::notice`, le fil et les réactions.
- `blocked.rs` : message d'une personne bloquée, replié ; « afficher » émet `ChatEvent::Reveal`
  avec `BLOCKED_REVEAL`.
