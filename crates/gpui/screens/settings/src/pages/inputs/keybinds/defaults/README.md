# Raccourcis clavier par défaut

Les raccourcis par défaut de Discord, en lecture seule, dans l'ordre et avec les libellés du client web.

## Qui fait quoi

- `mod.rs` : l'index ; il exporte `Cap`, `Entry`, `Group` et `default_section`.
- `entry.rs` : une ligne (libellé et combinaisons de touches), les touches (`Cap`).
- `group.rs` : un groupe (légende, note et carte des lignes séparées par un filet).
- `section.rs` : le titre et la liste des groupes, dans leur ordre.
- `data/` : le contenu des groupes, un fichier par ensemble de groupes.
