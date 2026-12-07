# text

## Qui fait quoi

- `words.rs` : la typographie des pages (titre, titre de section, description, intitulé) et `group` (intitulé, description et partie d'un champ).
- `link.rs` : `linked`, un texte dont une expression est un lien qui envoie une action (le lien vers une autre page des réglages).
  `web_linked` fait de même avec une adresse ouverte dans le navigateur (article d'aide de Discord) ; `web_linked_note` la pose dans un texte de 14 px atténué.
- `required.rs` : `required_group`, un `group` dont l'intitulé porte l'astérisque rouge des champs obligatoires du web (`--text-danger`).
- `page.rs` : `Page`, un titre avec sa description, puis des sections séparées par un trait.
