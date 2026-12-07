# list

`Menu` : les entrées (`item`), les séparateurs (`separator`) et les titres de groupe (`group`) et un élément libre (`element`, la rangée des réactions du menu d'un message). Un clic au-dehors appelle `on_dismiss`. Il se place avec un `Popout` nu.

## Qui fait quoi

- `builder.rs` : le menu et ses entrées.
- `view.rs` : le dessin et la fermeture.
- `sub.rs` : le sous-menu d'une entrée, ouvert à côté d'elle tant que le pointeur reste dessus. Chaque sous-menu remet au menu qui le porte l'état du suivant (`Sub::deeper`) : sans cela, un appui au troisième niveau (« Déplacer vers… » puis « Dossier ») passait pour un appui au-dehors et fermait tout.

## Mesures

Largeur de 144 à 320 px (188 px au moins pour un sous-menu ; un sous-menu fait 360 px de haut au plus et défile au-delà, `maxHeight: 360` du sous-menu du client web, comme le sous-menu des pages de « Paramètres du serveur »), bord de 8 px autour des entrées, séparateurs à 8 px de marge. Fond du thème relevé de `MENU_LIFT`, bord du voile clair à `MENU_BORDER_ALPHA` (0,44 sur le client web). Le sous-menu s'ouvre à 4 px du bord de l'entrée qui le porte, aligné sur le haut de cette entrée. Comme le client web, un sous-menu qui arriverait à moins de 48 px du bord droit de la fenêtre (`MENU_SUBMENU_FLIP_MARGIN`, `viewportPadding: 48` du client web) s'ouvre à gauche du menu (`Sub::leftward`, décidé d'après la place de l'entrée et la largeur du sous-menu mesurées à l'image précédente, puis `window.refresh`), et un sous-menu qui dépasserait le bas remonte pour tenir à `FLOATING_WINDOW_MARGIN` du bord, comme un menu racine (sans cela « Pour toujours », dernière durée du statut de la carte du compte, sortait de la fenêtre, et le sous-menu des rôles d'un membre recouvrait son menu). Un `deferred` n'est pas possible ici : le menu racine l'est déjà, et GPUI refuse un `deferred` dans un autre.
