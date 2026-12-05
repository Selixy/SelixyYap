# contacts/suggest

- `propose.rs` : `suggestions` compare chaque compte connu qui n'est sur aucune fiche aux comptes de chaque fiche et à son nom, garde pour chaque compte la fiche la plus sûre, et classe le tout par confiance puis par score. Une fusion refusée ne revient pas.
- `score/` : les preuves, les poids et la confiance (certaine, probable, incertaine).
- `tests.rs` : les tests des propositions.

Seules les conversations en tête à tête et les amis Discord sont connus (`known_people`) : un groupe n'entre jamais dans une suggestion. Chaque conversation reste seule tant que la personne ne fusionne pas : rien ne se fusionne de soi-même.

Pourquoi : à compléter.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `mod.rs`

Merges the person may want: a lone account that looks like a card's.

### `propose.rs`

The merges proposed between accounts no card holds and the cards, best first.
