# forum

## Qui fait quoi

- `card.rs` : `Card` et `card`, un post tel que la liste le montre (`SHOWN_TAGS` étiquettes au
  plus), et `pictures`, les images à charger.
- `board.rs` : `forum_cards` (les posts trouvés, ou les actifs puis les anciens sous leur titre),
  `forum_note` (la note à la place de la liste, et si elle est vide) et `forum_empty_words`.

## Comment

`card` et `forum_cards` reçoivent la fonction qui met l'heure en mots.
