# flow

Le texte d'un bloc : sa composition, son élément et ses couches dessinées.

## Qui fait quoi

- `compose/` : des passages d'un bloc au texte, aux styles, aux zones et aux places réservées.
- `line/` : l'élément d'un bloc et la souris.
- `pick/` : la sélection du bloc (mot, ligne, texte copié, surbrillance).
- `paint/` : les fonds sous le texte ; les couvercles, soulignements, émojis et queue par-dessus.

## Comment

GPUI n'a pas d'image dans une ligne : un émoji ou la queue réserve sa place par un texte invisible et insécable, puis se dessine aux positions que donne le `TextLayout`. La place réservée, faite de glyphes entiers, peut dépasser l’émoji : il se cale à son bord gauche, comme sur le web. Un émoji animé suit la règle des images du kit (`paint_inline`).
