# selixyyap-gpui-signin

La page de connexion de la fenêtre GPUI, copie de celle du client web de Discord (mot de passe, double authentification, code QR), et les avis du compte.

## Qui fait quoi

- `src/` : voir `src/README.md`.

## Contrat

- `SignIn::new(session, window, cx)`, montré tant que `signed_in` est faux, ou par-dessus la fenêtre pour ajouter un compte.
- `Notices::new(session, window, cx)`, l'avis du cœur une fois le compte là.
