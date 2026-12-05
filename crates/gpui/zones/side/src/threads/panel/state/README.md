# state

## Qui fait quoi

- `panel.rs` : `ThreadPanel`, sa liste alignée en bas et son champ.
- `sync.rs` : le suivi du cœur : rangées, brouillon, texte indicatif, et le clavier pris à
  l'ouverture puis rendu à la fermeture.
- `typing.rs` : la frappe, la validation et l'abandon du champ.
- `report.rs` : les messages en vue, signalés une fois le défilement posé, et la demande des
  messages précédents près du début.
