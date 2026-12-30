# accounts

Les comptes Discord enregistrés sur cet appareil, cinq au plus comme Discord.

## Qui fait quoi

- `store/` : le trousseau où vivent les secrets.
- `roster/` : `Roster`, la liste des comptes (pseudo, avatar) et le compte actif, gardée en JSON sous l'entrée `discord-accounts` ; `Account::folder`, le dossier de données d'un compte ; `login.rs`, `accepted`, la vérification d'un jeton enregistré. `change.rs` y ajoute un compte (`add`), en retire un (`remove`), change de compte actif (`switch`), laisse la liste sans compte actif quand Discord refuse le jeton (`sign_out`) et retient le pseudo et l'avatar du compte actif (`rename`).
- `migrate.rs` : `migrate`, `token_entry` et `user_id`.
- `tests/` : les tests, sur un trousseau en mémoire ; `flaky.rs` y simule un trousseau qui refuse une écriture, en perd une ou garde l'ancienne entrée, pour vérifier que la migration ne perd jamais le jeton ; `sign_out.rs` vérifie `sign_out` et `accepted` contre une fausse API qui répond 401.

## Comment

Le jeton de chaque compte a son entrée, `discord-token:<id>`. L'identifiant se lit dans la première partie du jeton, en base64, sans réseau.

L'ancienne entrée unique (`discord-token`, ou `discord-probe-token` avant elle) passe à son compte la première fois : le jeton est écrit sous `discord-token:<id>` et relu, la liste est écrite, et l'ancienne entrée n'est retirée qu'ensuite. Un jeton dont l'identifiant ne se lit pas reste où il est.

Ce compte-là garde le dossier de données d'avant (`root_folder`), pour ne rien retélécharger ; les suivants ont le leur, `accounts/<id>/`.
