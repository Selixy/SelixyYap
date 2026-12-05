# contacts/suggest/score

- `weights.rs` : tous les poids et seuils du score, en constantes nommées ; ce sont des valeurs de départ arbitraires, reprises du prototype B, à régler.
- `proofs/` : les preuves lisibles entre deux comptes (même numéro, même nom, même prénom) à partir de ce que l'application connaît : l'identifiant et le nom. Un nom qui est un numéro se lit comme un numéro (conversation Messenger chiffrée) et ne compte pas comme un nom.
- `judge.rs` : réunit les meilleures preuves d'une fiche et d'un compte seul, en déduit le score (plafonné) et la confiance : certaine avec un numéro, probable à partir de 45, incertaine à partir de 20.

Les preuves du prototype dont l'application n'a pas les données (même photo, photos différentes, conversations qui se répondent, pseudo) ne sont pas calculées.

Pourquoi : à compléter.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `judge.rs`

The confidence of a merge, from the best proofs between a card and an account.

### `mod.rs`

The proofs between two accounts and the confidence they give a merge.

### `weights.rs`

The weights and thresholds of the score, all in one place.
The values are arbitrary starting points taken from the prototype.
