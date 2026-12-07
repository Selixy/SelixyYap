# window

La fenêtre de réglages du client Discord : centrée par-dessus l'application assombrie, avec à gauche la colonne de navigation et à droite l'en-tête de la page et ses sections.

## Qui fait quoi

- `model.rs` : `NavGroup`, `NavSection` et `NavSubSection`, ce que la navigation affiche ; `danger` dessine une section en rouge (la Déconnexion).
- `nav.rs` : la colonne de gauche (compte, recherche, groupes, sections et sous-sections).
- `frame.rs` : `SettingsWindow`, la fenêtre entière, avec la croix et le défilement de la page ; la première section commence à 64 px du haut (`PAGE_TOP` plus `PAGE_LEAD`, la marge de `panel_nNq2Vb`), les suivantes à `SECTION_GAP`. `footer` est le pied de la colonne de navigation, posé au bout de la liste qui défile (réglages utilisateur seulement). `pinned` est l'élément collant d'une page (l'aperçu de l'Accessibilité) : il reste à 64 px du haut pendant que la page défile dessous.

## L'élément collant

Sur le web, l'aperçu de l'Accessibilité est `position: sticky` (`decorationWrapper_nNq2Vb`, `top: 64px`, 228 px de haut, 48 px de marge sous lui). Son `::before` peint le fond de la page de 64 px au-dessus jusqu'à 64 px au-dessous, sur 64 px de plus de chaque côté, avec un masque opaque jusqu'au bas de l'aperçu puis dégradé jusqu'à 12 px de la fin : le contenu qui passe dessous disparaît en fondu. GPUI n'a pas de `sticky` : `pinned_layer` pose l'aperçu par-dessus la liste qui défile, sur ce fond (`PINNED_HEIGHT`, `PINNED_OVERHANG`, `PINNED_FADE`), et la première section descend d'autant (`PINNED_HEIGHT` plus `PINNED_GAP`). La couche n'arrête pas la molette : la page défile aussi sous l'aperçu. Elle laisse libre la barre de défilement à droite.

## La barre de défilement

La page garde sa barre `auto` toujours visible : le client web a les mêmes règles (`.auto_tqapBM::-webkit-scrollbar-thumb` coloré par `--scrollbar-auto-thumb`, sans condition de survol). Les captures du banc web ne la montrent pas parce que son Chromium tourne avec `--hide-scrollbars`.

## Pourquoi

Les mesures sont celles relevées sur le client web : marge de 40 px autour de la fenêtre, 12 px de rayon, navigation de 260 px, en-tête de 48 px, colonne de page de 696 px.

Les traits suivent le web : très pâle sous l'en-tête (`HEADER_LINE_WASH`, le `--border-muted` de la règle `.contentHeader_3Rvb29`), bordure discrète (`Separator::subtle`, le `--border-subtle` de `.divider_ZaYWLb`) entre les sections.
