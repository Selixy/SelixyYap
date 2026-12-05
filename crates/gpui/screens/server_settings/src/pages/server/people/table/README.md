# table

Ce que partagent les listes de membres et d'invitations.

## Qui fait quoi

- `cells.rs` : `column` (une colonne proportionnelle), `columns` (une ligne de colonnes avec un emplacement de fin), `headings` (la ligne des titres) et `text_cell` (une cellule de texte coupée par des points de suspension).
- `chip.rs` : `role_chip`, la pastille du premier rôle détenu et le nombre des autres.

## Comment

Les colonnes et leurs parts viennent de `selixyyap_server_settings` (`MEMBER_COLUMNS`, `INVITE_COLUMNS`), les mêmes que ceux du cœur.
