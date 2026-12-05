# tab

`Tab` : l'onglet de la barre d'en-tête d'une page (En ligne, Tous, En attente). Texte discret, fond au survol, fond marqué quand il est choisi (`selected`). `underline()` en fait l'onglet d'une barre soulignée (`item_6zZYhF brand`, barre de la boîte de réception) : part égale de la barre, texte de 14 px en graisse 600, trait de 2 px sous l'onglet choisi. `call()` en fait l'onglet d'appel à l'action (fond d'accent). Texte en graisse 400, 500 pour l'appel à l'action (`item_6zZYhF` et son `span` dans `addFriend`).

## Qui fait quoi

- `builder.rs` : l'onglet et ses réglages.
- `view.rs` : le dessin.

## Pourquoi

Copie du client web de Discord : les onglets de la page Amis.
