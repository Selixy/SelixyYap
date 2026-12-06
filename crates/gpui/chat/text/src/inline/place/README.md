# place

Les icônes d'une pastille de salon ou de message, dessinées dans la place que leur réserve `flow/compose/place.rs`.

## Qui fait quoi

- `icon.rs` : `place_width`, la largeur d'une icône avec ses marges ; `paint_place`, son dessin.

## Comment

Mesures du client web de Discord (`iconMention`, `channelWithIcon`) :

- icône de salon et bulle de message : 1 em de côté, centrées sur la ligne, 4 px après (`MENTION_ICON_GAP`) ;
- chevron : 0,5 em de côté, 4 px avant et 2 px après, posé 1 px au-dessus de la ligne de base.

Les icônes sont celles du kit (`hash`, `chevron-right`, `message-circle`), aux chemins SVG du client web, dans l'encre de la mention.
