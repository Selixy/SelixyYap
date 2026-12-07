# state

## Qui fait quoi

- `composer.rs` : `Composer`, le brouillon et les fichiers en attente ; `insert` écrit au
  curseur, `Pick` demande le sélecteur.
- `facts/` : ce que le composeur montre, lu dans l'état : écriture, salon fermé, demande de
  message, réponse, message en cours de modification, ajout de fichiers, ligne « écrit… ».
- `events/` : les touches et le suivi de la session.
- `tests/` : la complétion de mots au clavier et l'édition à part de la barre.
