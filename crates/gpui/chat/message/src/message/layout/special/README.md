# special

## Qui fait quoi

- `system.rs` : message système, un signe dans la marge puis la phrase de
  `selixyyap_markdown::notice`, le fil et les réactions.
- `outcome.rs` : sous l'annonce d'un sondage clos, la carte de la réponse gagnante et « Voir le
  sondage », qui y saute. Sans gagnant, pas de carte : le web n'a pas été observé dans ce cas.
- `blocked.rs` : message d'une personne bloquée, replié ; « afficher » émet `ChatEvent::Reveal`
  avec `BLOCKED_REVEAL`.

La carte d'une annonce de fin de sondage suit `.container_D5ZFqQ` du web : gagnant (émoji de la
réponse dans un carré de 40 px, `.imageContainer_D5ZFqQ`), égalité avec sa part, ou aucun vote
(visage aux yeux en croix). La question est coupée à 50 caractères dans la phrase. L'égalité,
l'absence de vote et l'émoji n'ont pas été vus à l'écran sur le web : lus dans son code.
