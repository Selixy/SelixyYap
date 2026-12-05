# selixyyap-markdown

Le Markdown des messages, découpé comme le client Discord, sans dépendre d'une boîte à outils d'interface.

## Qui fait quoi

- `src/model/` : les morceaux de texte et les parties d'un corps (`Run`, `Part`, `Body`).
- `src/parse/` : l'analyse du Markdown et des émojis dans un corps.
- `src/notice/` : les notices, le style en ligne et le texte d'émojis seul.
- `src/tests/` : les tests du Markdown.

## Comment

La fenêtre GPUI (`gpui/chat`) la lit.
