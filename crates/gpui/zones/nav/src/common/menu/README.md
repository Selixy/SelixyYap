# menu

Le menu du clic droit, tiré des choix du cœur (`AppState::menu_choices`).

## Qui fait quoi

- `view.rs` : `Opened` et le menu posé à l'endroit du clic.
- `items/` : les choix du cœur rangés dans l'ordre et les groupes du client Discord, avec leurs sous-menus.
- `look/` : les libellés, les icônes, les groupes de chaque menu (`layout.rs`) et les choix des sous-menus (`notify.rs`).
- `act/` : l'action envoyée au cœur pour un choix ; le menu de la ligne « Événements ».
- `Opened.header` : le menu de l'en-tête d'un serveur propose les choix de l'en-tête, avec leurs icônes.

## Pourquoi

Le client Discord range chaque menu en groupes séparés par un trait ; un choix que `layout.rs` ne cite pas n'est pas affiché (archiver, copier le lien d'un serveur).
