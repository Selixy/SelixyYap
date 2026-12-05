# chat

Le rendu des messages, avec le comportement de Discord dans tous les contextes.

## Qui fait quoi

- `core/` : le contexte de rendu, les évènements et les images.
- `text/` : le texte d'un message et ses décorations, mentions et émojis.
- `people/` : les avatars, les pseudos et les badges.
- `message/` : le message complet ; c'est la crate `selixyyap-chat`, qui réexporte les autres.

## Comment

Une zone ne dépend que de `selixyyap-chat` : elle fabrique un `ChatContext`, dessine des `Message` et traite les `ChatEvent`.
