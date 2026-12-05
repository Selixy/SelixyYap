# capture

## Qui fait quoi

- `state.rs` : `Capture`, l'état global de la capture (ligne en cours, `Recorder`, modificateurs
  tenus, focus), `toggle`, `cancel`, `current` et `heard`, qui écrit le raccourci fini dans
  `layout.keybinds`.
- `listen.rs` : `listen`, qui branche les touches pressées, relâchées et les modificateurs sur la
  zone qui porte le focus de capture.
- `keys.rs` : de la touche GPUI à `Key` (code, nom montré, nom pour le portail), avec
  `selixyyap_settings`.

## Comment

Un clic sur le bouton d'une ligne fait porter le focus à la zone de capture et lance l'écoute ;
les touches tenues s'ajoutent au `Recorder`, qui rend le raccourci quand tout est relâché.
Échap sur une capture vide l'annule. La zone ne retient les touches que pendant une capture.
