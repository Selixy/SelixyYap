# selixyyap-chat-text

Le texte d'un message : décorations, mentions et émojis.

## Qui fait quoi

- `src/body/` : le corps d'un message ou d'un Markdown libre, et les couleurs du thème.
- `src/rich/` : `RichText`, `Look` et les blocs.
- `src/inline/` : les décorations, les mentions et les émojis.
- `src/flow/` : la composition, l'élément et le dessin du texte d'un bloc.

## Comment

L'analyse du Markdown vient de `selixyyap-markdown`. Un clic sur un lien émet un `ChatEvent` par le `ChatContext`.
