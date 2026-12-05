# desk

## Qui fait quoi

- `table.rs` : `Desk`, qui tient le client et le layout, garde une clé (`keep`), note un effet
  (`tell`) et joue un son avec le jeu et la sortie choisis (`play`).
- `effect.rs` : `Effect`, ce que la fenêtre doit encore faire après un changement.
- `bindings.rs` : `BindingChange::apply` change la liste des raccourcis ; `Desk::binding` ajoute, retire, active un raccourci ou change son action.
