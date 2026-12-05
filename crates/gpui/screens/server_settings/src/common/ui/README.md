# ui

## Qui fait quoi

- `screen.rs` : `Ui` et `Handle`, les alias du partagé pour `ServerSettings`, et `MenuHost` pour `ServerSettings`.
- `env.rs` : `Env`, ce qu'une liste virtuelle garde pour reconstruire un `Ui` au moment de dessiner ses lignes.
- `empty.rs` : `empty`, l'état vide d'une liste (un titre et son explication, centrés).
- `pager.rs` : `Pager` et `pager`, « Précédent », la page courante et « Suivant ».
