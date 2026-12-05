# icon_button

`IconButton` : une icône dans un carré cliquable, avec état sélectionné, état désactivé et info-bulle ; `plain` retire le fond et ne change que l'encre ; `secondary` en fait le petit bouton secondaire de Discord (`button_F7qvhY sm secondary`) : fond de bouton par défaut, bord discret, icône de 16 px ; `glyph_size` fixe la taille de l'icône quand Discord la pose plus petite que celle de la taille du bouton (20 px dans le bouton de 40 px de « Gérer les comptes »).

## Qui fait quoi

- `builder.rs` : le bouton et ses réglages.
- `glyph.rs` : `glyph_size`.
- `view.rs` : le clic et le dessin ; l'identifiant sert aussi de groupe de survol.
