# contacts/book

- `edit.rs` : `Book` (les fiches et les fusions refusées) ; créer une fiche à partir d'un compte (ce compte en est le compte principal), supprimer, lier, délier, choisir le compte principal. Un compte n'est que sur une fiche.
- `details.rs` : le nom propre à la fiche, retrouver une fiche, refuser une fusion.
- `tests.rs` : les tests du carnet.

Le carnet se sérialise : la fenêtre le garde dans `layout.json` (clé `contacts`).

Pourquoi : à compléter.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `details.rs`

A card's own name, finding a card, and the merges refused.

### `edit.rs`

The cards of this device: making one from an account, deleting them and linking their accounts.

### `mod.rs`

The book of cards and what is done with them.
