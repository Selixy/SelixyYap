# tab

`Tab` : l'onglet de la barre d'en-tête d'une page (En ligne, Tous, En attente). Texte discret, fond au survol, fond marqué quand il est choisi (`selected`). `underline()` en fait l'onglet d'une barre soulignée (`item_6zZYhF brand`, barre de la boîte de réception) : part égale de la barre, texte de 14 px en graisse 600, texte et trait de 2 px de la couleur de marque (`brand_text_color`) sur l'onglet choisi. `ruled()` en fait l'onglet de la fenêtre de profil : à la largeur de son texte, 14 px en graisse 600, 30 px de haut, trait blanc de 2 px sous l'onglet choisi (la barre et son filet sont à l'appelant). `call()` en fait l'onglet d'appel à l'action (fond d'accent). Texte en graisse 400, 500 pour l'appel à l'action (`item_6zZYhF` et son `span` dans `addFriend`).

## Qui fait quoi

- `builder.rs` : l'onglet, son choix (`selected`) et son clic.
- `variant.rs` : les variantes `underline`, `ruled` et `call`.
- `view.rs` : le dessin.

## Pourquoi

Copie du client web de Discord : les onglets de la page Amis.
