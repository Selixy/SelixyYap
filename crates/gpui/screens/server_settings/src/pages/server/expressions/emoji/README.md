# emoji

La page Emojis.

## Qui fait quoi

- `page.rs` : `emoji_page`, le titre, l'explication, « Téléverser un emoji », l'état vide, les noms des colonnes et la liste.
- `list/` : la liste virtuelle (`uniform_list`), ses lignes et le renommage.
- `dialog.rs` : la modale « Téléverser un emoji » (aperçu aux trois tailles, nom) et son champ de texte.

La page remplit la hauteur de la feuille (`Sheet::view_filled`) pour que seules les lignes visibles soient dessinées.
