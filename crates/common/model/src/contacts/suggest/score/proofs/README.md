# contacts/suggest/score/proofs

- `proof.rs` : les sortes de preuves (même numéro, même nom, même prénom) et ce que pèse chacune.
- `normalize.rs` : un numéro de téléphone (un `06…` devient `33…`) et un nom (casse, accents, ponctuation) ramenés à ce qui se compare.
- `traits.rs` : ce qu'un compte dit de lui-même (son numéro, son nom) et les preuves que deux comptes se donnent. Un nom qui est un numéro se lit comme un numéro (conversation Messenger chiffrée) et ne compte pas comme un nom.

Pourquoi : à compléter.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `mod.rs`

The proofs that two accounts are the same person, from what the app knows.

### `normalize.rs`

A phone number and a name, reduced to what two accounts can be compared on.

### `proof.rs`

The kinds of proof two accounts can give, and what each weighs.

### `traits.rs`

What an account says of itself, and the proofs two accounts give.
