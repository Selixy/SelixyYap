# widgets

Les briques de la page Accessibilité, réutilisées par ses sections.

## Qui fait quoi

- `mod.rs` : réexporte les briques.
- `row.rs` : `field_row` (libellé, description et contenu), `switch_row` (libellé, description et interrupteur) et `nothing`, l'action vide des liens et boutons sans effet.
- `pick.rs` : `options` (cases rondes et libellés), `picker` (liste déroulante affichée) et `select_row`.
- `scale/` : le curseur à repères, avec ses marques et ses graduations.

## Pourquoi

Les lignes du client web se construisent toutes de la même façon ; une brique par forme évite de les réécrire.
