# popout

`Popout` : une surface posée à une position de la fenêtre, par le coin choisi (`anchor`), ramenée dans la fenêtre. `local` compte la position depuis la place du `Popout` dans la mise en page, pour une surface ancrée sous un bouton. Un clic au-dehors appelle `on_dismiss` et s'arrête là : l'appui gauche qui ferme la surface n'atteint pas ce qui est dessous, donc un clic sur le bouton qui l'a ouverte la ferme sans la rouvrir aussitôt (un menu du kit fait de même ; l'appui droit, lui, passe, pour ouvrir un autre menu). `bare` retire le fond, pour un contenu qui a le sien, comme un menu.

Il est dessiné en différé : un `Popout` ne se place jamais dans le contenu d'un autre (GPUI s'arrête sur un différé imbriqué). Un sous-menu est un second `Popout`, voisin du premier ; un clic dans le second est un clic au-dehors du premier.

`priority` le dessine au-dessus des différés de rang moindre, pour un menu ouvert dans une modale différée (« Gérer les comptes ») : il se pose alors à côté de la modale, pas dedans.

## Qui fait quoi

- `builder.rs` : la surface et ses réglages.
- `options.rs` : `priority`, et `margin`, la marge gardée avec les bords de la fenêtre.
- `view.rs` : le dessin au-dessus du reste.

## Pourquoi

- L'appui qui ferme ne fait rien d'autre : « quand on a un panel qui est déroulé (comme une carte de profil par ex), il faut désactiver l'interaction pour le prochain clic, pour éviter de désafficher puis afficher instantanément (bug), c'est pas naturel comme comportement ».
