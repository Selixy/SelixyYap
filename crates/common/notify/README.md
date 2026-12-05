# selixyyap-notify

Les libellés des menus de notification, pour la fenêtre GPUI : le niveau (tous les messages, les @mentions, rien), le choix « par défaut » d'une catégorie ou d'un serveur, la sourdine d'un salon et ses durées.

## Qui fait quoi

- `src/labels.rs` : `level_name`, `inherited_name`, `mute_label`, `muting_name`.

## Pourquoi

Une seule définition des textes évite que les menus diffèrent.
