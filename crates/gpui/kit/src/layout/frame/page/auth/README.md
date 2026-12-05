# auth

La page de connexion du client web de Discord, mesurée sur discord.com/login (1280×800, profil neuf).

## Qui fait quoi

- `palette.rs` : `auth_box`, ses couleurs (le thème sombre de Discord, que la page garde toujours) et ses mesures .
- `view.rs` : `AuthPage`, le fond, le logo et la carte de 784 px, 32 px de marge intérieure, 64 px entre ses colonnes.

## Comment

Le fond de Discord est une illustration ; `AuthPage` en reprend les couleurs relevées aux coins et au centre en deux dégradés superposés.
