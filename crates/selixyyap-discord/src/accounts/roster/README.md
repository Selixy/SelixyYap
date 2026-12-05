# roster

La liste des comptes Discord enregistrés et le compte actif.

## Qui fait quoi

- `mod.rs` : `Account`, `Roster`, leur lecture et leur écriture sous l'entrée `discord-accounts`, `Account::folder`.
- `change.rs` : `add`, `remove`, `switch` et `rename`, chacun écrit la liste aussitôt.

## Comment

`add` écrit le jeton sous `discord-token:<id>` avant la liste ; `remove` écrit la liste avant d'effacer le jeton. `switch` refuse un compte absent de la liste. `rename` n'écrit rien quand le pseudo et l'avatar n'ont pas changé.
