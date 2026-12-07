# view

## Qui fait quoi

- `frame.rs` : le panneau : l'en-tête (plein salon et fermer), les messages et Échap.
- `row.rs` : une rangée : le bord de l'historique, le jour et le message ; le début du fil.
- `composer.rs` : le champ, le bandeau de réponse, ou le refus d'écrire.

La modification d'un message se fait dans sa ligne, avec l'éditeur en ligne de la conversation, que la
fenêtre donne au panneau (`set_editor`) : il n'y a qu'une modification à la fois, donc un seul éditeur.
