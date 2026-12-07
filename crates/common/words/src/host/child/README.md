# child

- `pipes.rs` : lance le programme par `selixyyap_plugins::command` (environnement vidé) ; un fil
  lit ses lignes, pour qu'une attente bloque sans jamais sonder.
- `process.rs` : `Process`, le programme lancé : la salutation du contrat, puis les échanges.
- `speak.rs` : `suggest` et `learn`. Le démarrage et la première réponse, qui lit les listes, ont 3 s ; les suivantes 250 ms. Passé le délai, `process.rs` envoie `cancel`.
- `stop.rs` : à l'arrêt son entrée est fermée ; il est tué s'il est encore là 200 ms après.
