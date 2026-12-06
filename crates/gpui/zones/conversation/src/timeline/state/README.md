# state

## Qui fait quoi

- `timeline.rs` : `Timeline` et le `ChatContext` qu'elle garde.
- `sync/` : la mise à jour de la liste, la place gardée et les sauts demandés par le cœur
  (voir son README).
- `report.rs` : les messages en vue, signalés à la session une fois le défilement posé.
- `tests/` : la liste garde la rangée du haut quand des rangées changent, arrivent ou partent pendant un défilement.
