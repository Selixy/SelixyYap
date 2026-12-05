# timeline

Les messages de la conversation, dans une `gpui::list` alignée en bas.

## Qui fait quoi

- `model/` : les rangées, tirées de l'état, et ce qui les distingue d'une version à l'autre.
- `state/` : `Timeline`, son suivi de la session, le défilement, les messages vus et la sélection de texte (`select.rs` : l'ordre des messages et le texte copié d'un message entier).
- `view/` : le dessin.

## Comment

Une rangée par message. Seules les rangées qui changent sont remplacées dans la liste
(`splice`), et le message en haut de la vue reste à sa place.

La barre de défilement est celle du kit (`ScrollbarOverlay`, large, comme `auto` chez Discord),
posée sur la `ListState`. Glisser la poignée ne passe pas par le gestionnaire de défilement de la
liste : le rendu signale alors la rangée du haut quand elle change, pour que l'historique se
charge aussi en glissant.
