# bar

La barre d'actions d'un message, montrée au survol.

## Qui fait quoi

- `pointer.rs` : `Pointer`, où est le pointeur (sur la rangée, sur la barre), gardé par message
  (`pointer`), et `watch`, l'élément qui le tient à jour.
- `quick.rs` : les trois premiers émojis rapides de la barre (`ChatEvent::React`) et leur séparateur.
- `actions.rs` : la barre, boutons de 28 px. Fil et conversation, dans l'ordre du web : réagir
  (`ChatEvent::AddReaction`), modifier sur son propre message (`ChatEvent::Edit`) ou répondre sur
  celui d'un autre (`ChatEvent::Reply`), transférer (`ChatEvent::Forward`), plus (`ChatEvent::Menu`,
  à gauche du bouton, comme sur le web). Recherche, épingles et boîte de
  réception : aller au message (`ChatEvent::Jump`). Aperçu : rien.

## Comment

La barre n'est construite que pour le message sous le pointeur. Elle déborde au-dessus de sa
rangée : elle arrête le survol de ce qu'elle couvre (`block_mouse_except_scroll`, la molette
passe), donc la rangée du dessus ne se met pas en surbrillance et sa barre ne sort pas. `watch`
pose une zone de survol sur la rangée et une sur la barre et compare, à chaque dessin, ce que
dit la fenêtre avec `Pointer` : au dessin la fenêtre connaît le survol de l'image en cours, y
compris après un défilement sans mouvement de souris. Un écart met `Pointer` à jour après le
dessin, ce qui redessine la vue.
