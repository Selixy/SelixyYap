# rich

## Qui fait quoi

- `embed/` : aperçus de liens et cartes de bot.
- `card/` : composants d'application.
- `markdown.rs` : le Markdown de ces deux, en `RichText` ; `flush_markdown`,
  sans la marge du premier bloc, pour l'aperçu d'un fichier texte, qui pose la
  sienne.


## Pourquoi

`markdown` n'agrandit jamais les émojis : le grand format ne vaut que pour le texte d'un message. `inked` écrit le titre d'un embed dans sa couleur (lien ou texte) tout en dessinant ses émojis. `mentioning` prend en plus les mentions de la source (description et valeurs de champs d'un embed) et leur donne la pastille de `.wrapper_NDaLCQ`.

- `ink.rs` : `inked`, le Markdown écrit dans une couleur donnée (titre d embed).
