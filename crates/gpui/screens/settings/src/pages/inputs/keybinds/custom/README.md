# Raccourcis clavier personnalisés

Raccourcis clavier personnalisés, avec le comportement du cœur :

- `page.rs` : la page, le bouton d'ajout et la zone qui porte le focus pendant une capture.
- `row.rs` : une ligne par raccourci (action choisie parmi `Action::OFFERED`, touches capturées,
  activation, suppression).
- `change.rs` : applique un `BindingChange` (défini dans `selixyyap_settings`) à
  `layout.keybinds` et l'écrit.
- `capture/` : la capture d'une combinaison de touches au clavier.
