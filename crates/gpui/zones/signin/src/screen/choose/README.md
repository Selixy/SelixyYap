# choose

« Choisir un compte », l'écran que le client web de Discord montre sur `/login` quand des comptes sont enregistrés (`MultiAccountStore`) : après une déconnexion, ou quand Discord a refusé la session (fermeture 4004).

## Qui fait quoi

- `view.rs` : `choose_account`, le titre « Choisir un compte », le texte d'aide, la liste et le bouton texte « Ajouter un compte », qui ouvre le formulaire.
- `list.rs` : la liste des comptes : sur fond `--background-mod-subtle`, une carte par compte (avatar de 40 px, nom, « Essaie de te reconnecter. » en rouge quand Discord refuse son jeton), « Connexion » (bouton secondaire) et « … » ; un séparateur entre deux cartes. Tant qu'un compte n'est pas vérifié, la liste ne montre qu'un indicateur de chargement.
- `menu.rs` : `Opened` et le menu de « … » avec « Déconnexion » (en rouge), qui retire le compte.

## Comment

- L'écran s'ouvre avec la page : `SignIn` envoie `Action::CheckDiscordAccounts`, qui vérifie chaque jeton enregistré par `GET /users/@me`, comme le hook de Discord au montage de la liste.
- « Connexion » d'un compte valide démarre sa session (`Action::SwitchDiscordAccount`) ; d'un compte refusé, il ouvre le formulaire, comme « Ajouter un compte ».
- « Retour » au-dessus du formulaire revient ici (`SignIn::set_choice`).

Règles et mesures relevées sur le client web : `docs/discord/signed-out.md`.
