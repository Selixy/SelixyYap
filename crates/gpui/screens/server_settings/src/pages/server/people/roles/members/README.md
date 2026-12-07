# members

L'onglet Membres d'un rôle.

## Qui fait quoi

- `page.rs` : `role_members`, la recherche, « Ajouter des membres », les notes et la liste virtuelle (`uniform_list`, seules les lignes visibles sont dessinées).
- `row.rs` : une ligne de membre (mesurée sur le web : 40 px de haut, avatar de 24 px, nom en 14 px semi-gras puis identifiant à l'encre secondaire, croix ronde de Discord `circle-x` de 16 px au bord droit, fond de survol) ; `names` sert au dialogue d'ajout. Le badge APP et le discriminant (#4501) du web manquent : `RoleMember` ne porte ni l'un ni l'autre.
- `add.rs` : le dialogue « Ajouter des membres » et ses candidats.
