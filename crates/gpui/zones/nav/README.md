# selixyyap-gpui-nav

La navigation : le rail des serveurs, la barre latérale et le panneau du compte.

## Qui fait quoi

- `src/common/` : le partagé (listes virtualisées, menu du clic droit, mesures).
- `src/panel/` : `AccountPanel`.
- `src/rail/` : `Rail`.
- `src/sidebar/` : `Sidebar`.

## Comment ça s'utilise

`Rail::new(session, window, cx)`, `Sidebar::new(session, window, cx)` et
`AccountPanel::new(session, window, cx)` ; `server_icon` dessine l'icône d'un serveur ailleurs.
Les dossiers dépliés et les catégories repliées durent le temps de la fenêtre.
