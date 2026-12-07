# emoji

La page Emojis.

## Qui fait quoi

- `page.rs` : `emoji_page`, le titre, l'explication, « Téléverser un emoji », l'état vide et la liste.
- `list/` : la liste virtuelle (`HuggingList`), une carte bordée par section avec les noms des colonnes, ses lignes et le renommage. Une section vide montre « Aucun », comme le web.
- `dialog.rs` : la modale « Téléverser un emoji » (aperçu aux trois tailles, nom) et son champ de texte.

La page remplit la hauteur de la feuille (`Sheet::view_filled`) pour que seules les lignes visibles soient dessinées.
- `uploader.rs` : le bouton, la note du glisser-déposer et le filet (`uploader_XTvD56`). Les fichiers
  déposés sur la page partent sans l'éditeur (`DropEmojis`).
