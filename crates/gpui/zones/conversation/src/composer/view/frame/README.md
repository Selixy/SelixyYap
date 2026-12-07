# frame

- `bar.rs` : la barre du bas.
- `inline.rs` : l'édition d'un message, comme le web : le champ et le seul bouton émoji dans le message, puis
  « échap pour annuler • entrée pour enregistrer ». C'est un second `Composer` (`Composer::inline`) : il garde les
  suggestions de mentions et d'émojis. La barre du bas ne change pas pendant ce temps.
