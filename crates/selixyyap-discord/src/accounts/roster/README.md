# roster

La liste des comptes Discord enregistrés et le compte actif.

## Qui fait quoi

- `mod.rs` : `Account`, `Roster`, leur lecture et leur écriture sous l'entrée `discord-accounts`, `Account::folder`.
- `login.rs` : `accepted`, si Discord accepte encore le jeton d'un compte enregistré : il le refuse sur un 401 ou un 403 de `GET /users/@me`, ou quand la réponse nomme un autre compte ; toute autre erreur le laisse valide. C'est la règle de la liste des comptes du client web de Discord (`MULTI_ACCOUNT_VALIDATE_TOKEN`).
- `change.rs` : `add`, `remove`, `switch`, `sign_out` et `rename`, chacun écrit la liste aussitôt.

## Comment

`add` écrit le jeton sous `discord-token:<id>` avant la liste ; `remove` écrit la liste avant d'effacer le jeton. `switch` refuse un compte absent de la liste. `sign_out` laisse la liste sans compte actif et garde chaque compte avec son jeton : c'est ce que fait le client de Discord quand le gateway refuse le jeton (fermeture 4004), il efface le jeton principal et garde le compte dans sa liste de comptes. `rename` n'écrit rien quand le pseudo et l'avatar n'ont pas changé.
