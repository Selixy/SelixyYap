# accounts/store

Où vivent les secrets des comptes Discord.

## Qui fait quoi

- `mod.rs` : `Vault`, lire, écrire et retirer un secret par son nom.
- `keyring.rs` : `Keyring`, le trousseau du système, sous un nom de service.
- `memory.rs` : `Memory`, un trousseau en mémoire, pour le faux Discord et les tests.

## Comment

Un secret absent se lit `None` ; le retirer deux fois ne fait rien de plus.
