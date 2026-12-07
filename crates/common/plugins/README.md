# selixyyap-plugins

Les plugins de SelixyYap, sans rien de la fenêtre : un plugin est un programme à part, que SelixyYap n'embarque pas.

## Qui fait quoi

- `src/` : le code, rangé par responsabilité.
- `tests/` : la recherche du programme, l'état et l'import d'un ZIP.

## Pourquoi

La crate ne dépend ni de la fenêtre ni du cœur : la page des réglages et l'hôte des processus lisent la même définition.
