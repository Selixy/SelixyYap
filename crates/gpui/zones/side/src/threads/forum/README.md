# forum

Les posts d'un salon forum, à la place des messages, tant que le cœur montre un forum et
qu'aucun nouveau post ne s'écrit. Les posts sont dans l'ordre du cœur : épinglés d'abord, puis
selon le tri du salon (dernière activité ou création), les anciens ensuite. Un clic ouvre le
post à côté, avec Maj en plein salon. Le tri du bouton « Trier et afficher » envoie `SortPosts`. La fin de la liste qui approche demande la suite
(`MorePosts`).

## Qui fait quoi

- `state.rs` : `Forum`, ses cartes suivies du cœur et sa recherche.
- `view.rs` : la colonne du haut, l'invitation du forum vide, la note et la liste virtualisée.
- `toolbar.rs` : la carte de recherche avec « Nouveau post », le bouton « Trier et afficher » et
  son menu.
- `card/` : la carte d'un post.

## Comment ça s'utilise

```rust
cx.new(|cx| Forum::new(session, window, cx))
```

La vue ne montre rien hors d'un forum. Les images des cartes ne se demandent qu'une fois la
carte dessinée.
