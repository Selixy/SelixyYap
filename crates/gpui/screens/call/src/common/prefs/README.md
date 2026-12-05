# prefs

- `store.rs` : les changements faits pendant que la fenêtre tourne, écrits dans `layout.json` hors
  aperçu.
- `join.rs` : le micro et le casque, en appel ou à l'arrivée.
- `sound.rs` : les sons et la suppression de bruit.
- `person.rs` : le volume et la sourdine d'une personne, le volume des périphériques.

## `Kept`

`Session::layout` garde les valeurs lues au démarrage : ce que cette vue change est gardé ici et
repris à chaque écriture.
