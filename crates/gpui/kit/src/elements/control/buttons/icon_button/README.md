# icon_button

`IconButton` : une icône dans un carré cliquable, avec état sélectionné, état désactivé et info-bulle ; `plain` retire le fond et ne change que l'encre ; `hover_ground` lui rend le fond au survol des boutons de la barre de saisie (`button_hfM7yP:hover`, `--interactive-background-selected`), avec l'encre secondaire au repos et pleine au survol ; `secondary` en fait le petit bouton secondaire de Discord (`button_F7qvhY sm secondary`) : fond de bouton par défaut, bord discret, icône de 16 px, ou la taille donnée par `glyph_size` ; `glyph_size` fixe la taille de l'icône quand Discord la pose plus petite que celle de la taille du bouton (20 px dans le bouton de 40 px de « Gérer les comptes »).

## Qui fait quoi

- `builder.rs` : le bouton et ses réglages.
- `glyph.rs` : `glyph_size`, et `ink`, la couleur de l'icône gardée au survol (le vert de la mise à jour).
- `ground.rs` : `hover_ground`.
- `view.rs` : le clic et le dessin ; l'identifiant sert aussi de groupe de survol.
