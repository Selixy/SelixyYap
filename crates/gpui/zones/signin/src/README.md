# selixyyap-gpui-signin

La connexion au compte dans la fenêtre GPUI, copie de la page de connexion du client web de Discord : mot de passe et double authentification à gauche, code QR à droite.

## Qui fait quoi

- `src/screen/` : `SignIn`, la page, et « Choisir un compte » (`screen/choose/`).
- `src/form/` : la colonne de gauche selon l'étape (mot de passe, double authentification, captcha, compte désactivé).
- `src/link/` : la colonne du code QR.
- `src/account/` : `Notices`.
- `src/common/` : `signed_in` et les textes de la page.

## Contrat

- `SignIn::new(session, window, cx)`, montré tant que `signed_in` est faux, ou par-dessus la fenêtre quand on ajoute un compte (`AppState::adding_account`).
- `Notices::new(session, window, cx)`, l'avis du cœur une fois le compte là.

Les textes viennent des clés `signin.*` de `translations/`, ceux du client web de Discord.
