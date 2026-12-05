# list

La liste des rôles.

## Qui fait quoi

- `page.rs` : `roles_list`, le titre, la carte @everyone, la recherche, « Créer un rôle » et le tableau.
- `row.rs` : une ligne (poignée, marque, cadenas, nom, pastille, nombre de membres, modifier, plus).
- `menu.rs` : le bouton « Plus » et son menu (monter, descendre, dupliquer, supprimer).
- `drag.rs` : la poignée, sa pastille de glissement et la cible de dépôt, qui envoient `RoleInput::Move`.

## Comment

Glisser une poignée sur une ligne la déplace à cette place ; la poignée n'existe que sans recherche, hors verrou et hors enregistrement.
