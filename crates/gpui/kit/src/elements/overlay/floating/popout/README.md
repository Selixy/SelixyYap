# popout

`Popout` : une surface posée à une position de la fenêtre, par le coin choisi (`anchor`), ramenée dans la fenêtre. `local` compte la position depuis la place du `Popout` dans la mise en page, pour une surface ancrée sous un bouton. Un clic au-dehors appelle `on_dismiss`. `bare` retire le fond, pour un contenu qui a le sien, comme un menu.

Il est dessiné en différé : un `Popout` ne se place jamais dans le contenu d'un autre (GPUI s'arrête sur un différé imbriqué). Un sous-menu est un second `Popout`, voisin du premier ; un clic dans le second est un clic au-dehors du premier.

`priority` le dessine au-dessus des différés de rang moindre, pour un menu ouvert dans une modale différée (« Gérer les comptes ») : il se pose alors à côté de la modale, pas dedans.

## Qui fait quoi

- `builder.rs` : la surface et ses réglages.
- `priority.rs` : `priority`.
- `view.rs` : le dessin au-dessus du reste.
