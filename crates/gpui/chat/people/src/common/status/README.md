# status

La ligne d'état sous un nom (liste des MP, membres).

## Qui fait quoi

- `model.rs` : `StatusLine`, ce qu'elle montre, et `StatusLine::blank` quand il n'y a rien à montrer.
- `render.rs` : icône de l'activité en cours (manette verte pour un jeu, grise sinon) avec une infobulle au nom de
  l'activité, puce quand un statut personnalisé suit, puis le statut (émoji personnalisé en image) ou, sans statut,
  le nom de l'activité ; le texte se tronque par « … ».
- `mark.rs` : `voice_mark`, le haut-parleur vert (12 px) d'une personne en salon vocal, avec l'infobulle « Dans un
  salon vocal (salon) » posée au-dessus de l'icône, centrée, au survol (`above_tip` du kit). `voice_icon`
  choisit le haut-parleur à cadenas d'un salon privé, comme le web.
