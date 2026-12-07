# table

Ce que partagent les listes de membres et d'invitations.

## Qui fait quoi

- `cells.rs` : `column` (une colonne proportionnelle), `fixed_column` (une colonne partant de sa largeur en pixels, marges comprises), `columns` (une ligne de colonnes avec un emplacement de fin), `headings_with` (la ligne des titres, 78 px avec un filet au-dessus) et `text_cell` (une cellule de texte qui se replie).
- `chip.rs` : `role_chip`, la pastille du premier rôle détenu et le nombre des autres ; `code_chip`, celle d'un code d'invitation avec l'icône de lien.

## Comment

Les colonnes et leurs parts viennent de `selixyyap_server_settings` (`MEMBER_COLUMNS`, `INVITE_COLUMNS`), les mêmes que ceux du cœur.
