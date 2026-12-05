# panel

Le fil ouvert à côté du salon, tant que le cœur en porte un (`OpenAside`). Une recherche
affichée le cache.

## Qui fait quoi

- `state/` : `ThreadPanel`, son suivi du cœur, sa frappe et les messages vus.
- `rows/` : les rangées et la mise à jour de la liste.
- `view/` : le dessin.

## Comment ça s'utilise

```rust
cx.new(|cx| ThreadPanel::new(session, window, cx))
```

La vue ne prend aucune place sans fil ouvert. Elle se range à côté de la conversation, avec la
liste des membres, qui s'efface alors. Échap annule la réponse ou la modification, sinon ferme
le fil.
