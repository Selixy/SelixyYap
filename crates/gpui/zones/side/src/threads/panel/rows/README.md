# rows

## Qui fait quoi

- `model.rs` : `Row`, un message du fil avec son jour, son groupe et la réponse en cours, et
  `Edge`, le bord de l'historique porté par la première rangée.
- `splice.rs` : `follow`, la liste mise à jour là où les rangées changent, le message en haut de
  la vue gardé à sa place.
