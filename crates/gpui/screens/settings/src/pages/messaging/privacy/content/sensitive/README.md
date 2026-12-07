# sensitive

« Filtres de contenu sensible » (`.tabbedSettingsContainer_9mZA96`).

- `block.rs` : titre, note avec « En savoir plus », puis les onglets à côté du panneau
  (`.container_GDNGH2` : 16 px ; `gap: --space-48`).
- `tabs.rs` : les deux onglets verticaux (`.tab_9mZA96.vertical_9mZA96` : filet de 1 px, 2 px et couleur
  de marque pour l'onglet choisi ; `.tabs_qVK4bU` : 12 px en haut).
- `rows.rs` : les trois lignes (`.selectItemRow_oj89HP` : 4 px, filet `--border-subtle`) et la note.
- `picker.rs` : la valeur, sans cadre (`data-variant="text-only"`, `.select_oj89HP` : 140 px), et sa liste
  Montrer / Flou / Bloquer.

La liste s'ouvre au point cliqué, comme les autres listes des réglages ; le web l'ancre sous la valeur.
L'onglet choisi est un état de la fenêtre, pas un réglage.
