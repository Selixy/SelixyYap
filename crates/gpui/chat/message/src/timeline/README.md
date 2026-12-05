# timeline

Ce qui relie les messages d'une conversation.

## Qui fait quoi

- `group.rs` : `grouped`, la suite d'un même auteur, selon `ChatMessage::continues`
  de `common/model`.
- `divider.rs` : `Divider`, séparateur de date (`Divider::day`), de nouveaux messages
  (`Divider::unread`), ou les deux (`with_unread`).
