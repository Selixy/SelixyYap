# model

Les lignes du rail, tirées de l'état du cœur.

## Qui fait quoi

- `row.rs` : `Row`, `Tile`, `Kind`, `Preview` et `Group` (la place d'une tuile dans un dossier ouvert : en-tête, dernière).
- `build.rs` : les tuiles des messages privés non lus, des serveurs et des
  dossiers, d'après `selixyyap-nav`, qui tient aussi leurs marques.
