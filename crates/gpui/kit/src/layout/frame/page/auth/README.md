# auth

La page de connexion du client web de Discord, mesurée sur discord.com/login (1280×800, profil neuf).

## Qui fait quoi

- `palette.rs` : `auth_box`, ses couleurs (le thème sombre de Discord, que la page garde toujours) et ses mesures. Celles de « Choisir un compte » viennent des règles de Discord : `chooseAccountHelpText_q5Xssk` (marge de 8 et 24 px), `actions_q5Xssk` (28 et 12 px), `list_xu8B3s` (fond `--background-mod-subtle`, rgba(151, 151, 159, 0,12)), `separator_xu8B3s` (1 px de `--border-subtle`, la même teinte à 0,12, décalé de 16 px) ; l'écart de 16 px sous « Retour » est mesuré sur discord.com/login.
- `view.rs` : `AuthPage`, le fond, le logo et la carte de 784 px (`authBoxExpanded_rN1Ls3`), 32 px de marge intérieure, 64 px entre ses colonnes. La carte prend le style donné par l'appelant (`Styled`) : « Choisir un compte » la met à 480 px (`authBox_rN1Ls3`) avec 24, 16 et 16 px de marge (`chooseAccountAuthBox_q5Xssk`).

## Comment

Le fond de Discord est une illustration ; `AuthPage` en reprend les couleurs relevées aux coins et au centre en deux dégradés superposés.
