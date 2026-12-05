# state

## Qui fait quoi

- `composer.rs` : `Composer`, le brouillon et les fichiers en attente ; `insert` écrit au
  curseur, `Pick` demande le sélecteur.
- `facts.rs` : ce que le composeur montre, lu dans l'état : écriture, salon fermé, demande de
  message, réponse ou édition, ajout de fichiers, ligne « écrit… ».
- `events/` : les touches et le suivi de la session.
