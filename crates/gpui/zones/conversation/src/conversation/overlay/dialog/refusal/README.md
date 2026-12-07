# refusal

L'alerte d'un vote refusé, tant que l'état porte `vote_refused`.

- `dialog.rs` : `VoteRefused`, une `Modal` de taille `Alert` (400 px, `.size-sm_dvN-MP`) : le sous-titre
  prend toute la largeur et la croix fait 20 px (`.headerTrailing_dvN-MP`).

Le client web appelle son alerte simple (module 579872, `size: "sm"`) avec le titre `iufib1`,
le message du premier champ fautif, sinon celui de Discord, sinon « An unexpected error
occurred. » (`getAnyErrorMessage` de son `APIError`, que le web ne traduit pas : la clé
`polls.unexpected_error` garde l'anglais dans les deux langues ; son repli `eAn6z2`
n'est donc jamais atteint), et un seul bouton `BddRzS`. Le vote affiché est
repris par le protocole avant que l'alerte s'ouvre.
