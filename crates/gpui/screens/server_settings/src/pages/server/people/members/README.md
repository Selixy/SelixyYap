# members

La page « Membres » : la liste des membres du serveur, une page à la fois.

## Qui fait quoi

- `page.rs` : `members_page`, le titre, les titres de colonnes, la liste virtuelle (`uniform_list`, seules les lignes visibles sont construites, relues dans la session à chaque dessin) et le pied de page.
- `row.rs` : une ligne (nom coloré par le premier rôle coloré, ancienneté dans le serveur, ancienneté du compte, façon de rejoindre pour qui gère le serveur, rôles, signaux avec infobulle) ; un clic ouvre le profil.
- `bars.rs` : le haut de la liste (titre, recherche, tri) et son pied (taille de page, nombre de membres, pagination).
- `fields.rs` : le champ de recherche (`members_fields`) ; la frappe attend `SETTLE` avant de chercher, Entrée cherche tout de suite.
- `check.rs` : les cases à cocher, une par ligne et une pour toute la page dans l'en-tête ; la sélection est tenue par l'écran (`Local::checked`), sans action du cœur.

## Comment

Les actions sont celles du cœur : `Action::Members` avec `MemberInput::{Search, Sort, Page, PageSize}`. Les colonnes, les signaux et la couleur du nom viennent de `selixyyap_server_settings`, comme le cœur les donne.

## Écarts avec la version précédente

Le menu d'un membre (bouton « Plus d'options » et clic droit) est absent de la fenêtre GPUI : seule l'ouverture du profil est portée.

## Écarts avec le client web

« Select by List » et « Congédier » n'ont pas d'action dans le cœur : ils ne sont pas portés. La case « Afficher les membres dans la liste des salons » n'a pas non plus d'action.
