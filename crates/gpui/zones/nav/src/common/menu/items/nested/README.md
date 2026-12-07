# nested

Les entrées des sous-menus, que `entry/` accroche sous l'entrée qui les ouvre.

## Qui fait quoi

- `levels.rs` : `submenu`, une entrée par choix (durées de sourdine, niveaux de notification),
  qui envoie au cœur le changement du choix ; `radios` fait des niveaux des entrées à bouton radio.
- `people/` : les sous-menus d'une personne (serveurs où l'inviter, rôles) ; voir son `README.md`.
- `server/` : les sous-menus d'un serveur (pages des réglages, « Déplacer vers… », copies).
