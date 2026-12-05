# window

La fenêtre de réglages du client Discord : centrée par-dessus l'application assombrie, avec à gauche la colonne de navigation et à droite l'en-tête de la page et ses sections.

## Qui fait quoi

- `model.rs` : `NavGroup`, `NavSection` et `NavSubSection`, ce que la navigation affiche.
- `nav.rs` : la colonne de gauche (compte, recherche, groupes, sections et sous-sections).
- `frame.rs` : `SettingsWindow`, la fenêtre entière, avec la croix et le défilement de la page ; la première section commence à 64 px du haut (`PAGE_TOP` plus `PAGE_LEAD`, la marge de `panel_nNq2Vb`), les suivantes à `SECTION_GAP`.

## Pourquoi

Les mesures sont celles relevées sur le client web : marge de 40 px autour de la fenêtre, 12 px de rayon, navigation de 260 px, en-tête de 48 px, colonne de page de 696 px.
