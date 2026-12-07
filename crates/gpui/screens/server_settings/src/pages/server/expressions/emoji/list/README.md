# list

La liste des emojis, sans copie des données à chaque rendu.

## Qui fait quoi

- `counts.rs` : `Counts` et `Slot`, la correspondance entre l'indice d'une ligne et un titre de section (emojis, emojis animés), les noms des colonnes ou le n-ième emoji de la section.
- `rows.rs` : `emoji_list`, la `HuggingList` (lignes de hauteurs différentes) ; la fermeture relit l'état de la session et ne construit que les lignes visibles.
- `row/` : une ligne (image, nom modifiable sur place, auteur du téléversement, suppression).
- Le compte des emplacements est en encre normale (`description_UGw2wN`), pas atténuée.
- `rename.rs` : `rename_fields` (le champ de la ligne en cours de renommage), `rename` et `commit_rename`, qui envoie `EmojiInput::Rename` à Entrée, au renommage d'une autre ligne, au téléversement et à la suppression.
