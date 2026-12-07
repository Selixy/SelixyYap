# icon

- `name.rs` : l'énumération `Icon`, générée par `build.rs` depuis le dossier des SVG (`trash-2.svg` donne `Icon::Trash2`).
- `assets.rs` : `Assets`, la source d'assets GPUI qui sert les icônes ; le programme la déclare une fois avec
  `Application::new().with_assets(Assets::over(dossier))`. Un fichier `dossier/icons/<nom>.svg` remplace l'icône du
  même nom ; sans lui, celle du programme reste.
- `fetched.rs` : `set_fetched` donne le dossier des images récupérées par `scripts/fetch-logos`, `fetched_file`
  cherche `<groupe>/<nom>.svg` ou `.png` (le groupe vide est la racine) et garde la réponse. Un nom qui n'est pas
  fait de lettres, chiffres, `-` et `_` n'est pas cherché : le type d'une connexion vient du serveur.

Pourquoi : les images de Discord et les marques ne sont pas dans le dépôt (`docs/bridges.md`).
