# model

## Qui fait quoi

- `row.rs` : `Row`, son bord d'historique (`Edge`) et la construction des rangées : groupes,
  dates, non-lus, réponse en cours.
- `snapshot.rs` : `Marks`, ce que la timeline lit dans l'état en plus des messages.
- `diff/` : les remplacements à faire dans la liste.
- `guild.rs` : `guild_name`, le nom du serveur quand la conversation affiche son accueil (premier salon textuel, historique atteint).
