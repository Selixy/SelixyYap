# common

Ce que partagent le fil à côté, la liste des fils et les forums.

## Qui fait quoi

- `card.rs` : `thread_card`, la carte cliquable d'un fil ou d'un post, `thread_slot`, sa place
  avec le titre de sa section, et `loading_line`.
- `open.rs` : `opening`, le clic qui ouvre un fil, suivi au besoin d'une autre action. `Opens`
  dit où : `InPlace` ouvre en plein salon (`Open`) et Maj à côté (`OpenAside`), `Beside` fait
  l'inverse.
- `open.rs` donne aussi `prefetching`, le survol d'une carte : resté dessus, il demande `PrefetchHistory` du fil.
- `query.rs` : `Query`, un champ de recherche, avec la loupe en tête quand il est encadré : Entrée cherche, le champ vidé ou Échap abandonne.
- `scroll.rs` : `near_end`, la fin d'une liste qui approche, et `refill`, une liste remplie à
  nouveau à la même place.
