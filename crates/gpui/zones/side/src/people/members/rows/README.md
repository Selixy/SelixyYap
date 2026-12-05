# rows

## Qui fait quoi

- `row.rs` : `RowLook`, ce qu'il faut pour dessiner les lignes, et `row`, une ligne à hauteur fixe de 42 px (1 px de marge autour de la rangée, comme le client web).
- `member.rs` : la rangée d'un membre, un `ListItem` dont le clic émet `ChatEvent::Person`.
- `parts/` : l'avatar et la plaque (l'image, puis sa teinte de gauche à droite), le pseudo et ses badges, l'activité.
