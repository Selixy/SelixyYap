# screen

`SignIn`, la page de connexion du client web de Discord.

## Qui fait quoi

- `signin.rs` : `SignIn`, ses champs (e-mail ou téléphone, mot de passe masqué, code de la double authentification) et le code QR affiché ; il demande le code QR dès qu'aucune liaison n'est en cours.
- `actions.rs` : l'envoi d'une action, `submit` (Entrée ou « Connexion » selon l'étape), `log_in`, `reveal` (l'œil du mot de passe), `back`.
- `view.rs` : `AuthPage` (kit) avec la colonne de l'étape à gauche et, à l'étape du mot de passe, le code QR à droite.

## Comment

Échap ferme la page quand elle sert à ajouter un compte : le compte actif reste connecté pendant ce temps.
