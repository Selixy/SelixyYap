# friends

La page Amis, copie de celle du client web de Discord.

## Qui fait quoi

- `page.rs` : `Friends`, l'onglet montré, les champs de recherche et d'ajout, la page.
- `header.rs` : l'en-tête (l'icône dans une case de 32 px, comme `iconWrapper`), ses onglets (En ligne, Tous, En attente, Bloqués s'il y en a, Ajouter) et le bouton de nouveau message privé.
- `panes/` : l'onglet Ajouter (il ouvre et ferme la demande d'ami du cœur) et la colonne « En ligne » des activités des amis.
- `lists/` : la liste de chaque onglet.

## Pourquoi

Discord seul : aucune messagerie à choisir. L'ajout d'ami est un onglet de la page, comme sur le web, plus une fenêtre.
