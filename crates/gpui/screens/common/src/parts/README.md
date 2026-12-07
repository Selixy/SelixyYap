# parts

## Qui fait quoi

- `layout.rs` : la pile, la page, la ligne, le séparateur et le groupe titré.
- `block.rs` : la section d'une page de réglages du client (`page_section`, titre de 24 px ; `page_section_about`, avec une note sous le titre et les lignes 21 px sous elle).
- `section.rs` : le libellé d'un réglage (`setting_label`), sa ligne (`setting_row`, libellé et note à gauche, contrôle à droite) `control_item` (la ligne `.baseControlItem_FiiQ6I`, avec son image à gauche ; cliquable ou non : marge intérieure de 12 px débordant d'autant, rayon `--radius-lg`, fond au survol) et `divided`, des lignes séparées par un filet.
- `words/` : le texte seul et le texte à lien.
