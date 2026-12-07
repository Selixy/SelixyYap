# section

La liste des pages des réglages : sections, sous-sections et leur place dans la navigation, dans l'ordre du client web de Discord.

## Qui fait quoi

- `mod.rs` : l'énumération `Section`, son titre, son identifiant et son icône.
- `subs.rs` : les sous-sections de chaque section, avec leur titre traduit.
- `groups.rs` : les groupes de la navigation et leur ordre.
- `page.rs` : la page de chaque section (`page_sections`), son élément collant (`page_pinned`, l'aperçu de l'Accessibilité) et la hauteur où un saut de la navigation pose une section sous lui (`pinned_lift`, `PINNED_JUMP`, 246 px : le trait de la section y arrive sur le web).

## Pourquoi

La navigation montre toutes les entrées du client web, dans ses groupes et son ordre.
