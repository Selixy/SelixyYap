# selixyyap-chat

Le message complet et l'entrée du module chat, qui réexporte `core`, `text` et `people`.

## Qui fait quoi

- `src/message/` : `Message`, sa rangée, ses dispositions et ses parties.
- `src/accessories/` : images, fichiers, vocaux, stickers, embeds, composants, sondages, fils,
  réactions.
- `src/timeline/` : `grouped` et `Divider`.
- `src/common/` : constantes et briques partagées.

## Comment ça s'utilise

```rust
Message::new(message, ctx)
    .grouped(grouped(previous, &message))
    .fresh(index >= first_new)
    .replying(replying)
```

La disposition suit `ctx.density`, les heures suivent `ctx.clock`, les actions suivent `ctx.surface`. Les clics émettent un
`ChatEvent` par `ctx`.
