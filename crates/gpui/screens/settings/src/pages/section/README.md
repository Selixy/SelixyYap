# section

La liste des pages des réglages : sections, sous-sections et leur place dans la navigation, dans l'ordre du client web de Discord.

## Qui fait quoi

- `mod.rs` : l'énumération `Section`, son titre, son identifiant et son icône.
- `subs.rs` : les sous-sections de chaque section, avec leur titre traduit.
- `groups.rs` : les groupes de la navigation et leur ordre.
- `page.rs` : la page de chaque section (`page_sections`) et `has_page`, qui dit si la section a une page ; la navigation ne montre que les sections pour lesquelles `has_page` est vrai.

## Pourquoi

La navigation ne montre que les sections dont la page existe dans le code : une entrée sans page ouvrirait un écran vide.
