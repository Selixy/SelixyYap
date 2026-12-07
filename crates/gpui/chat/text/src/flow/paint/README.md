# paint

Les couches dessinées autour du texte d'un bloc.

## Qui fait quoi

- `geometry.rs` : `Placed`, un texte mis en page, et les rectangles qu'un passage y occupe, ligne repliée par ligne repliée.
- `under.rs` : les pastilles et les fonds, sous le texte.
- `tip.rs` : l'infobulle d'un émoji personnalisé survolé (`.richTooltip_ZDdyhE`,
  `.richTooltipContent_xlDuA-`) : l'image en 48 px, le nom, « Clique pour en savoir plus ».
  La bulle se centre sur l'image dessinée (`emoji_bounds`), pas sur la place réservée,
  plus large.
  La peinture retient l'émoji sous le pointeur (la seule phase où un recouvrement est connu),
  et l'image suivante pose la bulle dessus. Les émojis Unicode n'en ont pas encore.
- `over.rs` : les émojis, la queue, les couvercles de spoilers et le soulignement au survol, par-dessus.
