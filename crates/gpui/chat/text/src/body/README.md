# body

Le corps d'un message, analysé par `selixyyap-markdown`.

## Qui fait quoi

- `parse.rs` : `body_of`, le corps d'un message : avis, texte brut ou Markdown, mentions, spoilers révélés, salons et émojis.
- `free.rs` : `markdown_body`, un Markdown sans message (embeds, cartes).
- `tone.rs` : `Tone`, les couleurs du thème que le corps désigne sans connaître le thème, résolues au dessin.
