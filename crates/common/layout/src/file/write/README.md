# write

Chaque changement pose sa clé dans le fichier tel qu'il est gardé en mémoire, sans toucher au reste ; un fil l'écrit une seconde après le dernier changement, et une lecture ou la fin de la fenêtre écrit d'abord ce qui attend.

## Qui fait quoi

- `store.rs` : `store`, la file d'attente, la mise de côté d'un fichier qui n'est pas un layout (`layout.json.unread`) et le fil d'écriture.
- `flush.rs` : `flush` et `flush_all` ; un dossier disparu n'est pas recréé.
- `tests.rs` : les tests de l'écriture.
