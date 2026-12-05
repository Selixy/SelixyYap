# roles

La page « Rôles » : la liste des rôles dans leur ordre, l'éditeur d'un rôle (onglets Affichage, Permissions et Membres) et les dialogues.

## Qui fait quoi

- `frame/` : l'aiguillage liste ou éditeur, les champs de texte, la confirmation de suppression.
- `list/` : la liste des rôles avec recherche, création et réordonnancement.
- `editor/` : l'éditeur d'un rôle, ses onglets Affichage et Permissions.
- `members/` : l'onglet Membres du rôle et le dialogue d'ajout de membres.

## Comment

Les actions partent en `Action::Roles(RoleInput)`. Ce qui peut changer vient du cœur (`RoleRules`) : un rôle au niveau du sien ou au-dessus est verrouillé, avec les mots de Discord.
