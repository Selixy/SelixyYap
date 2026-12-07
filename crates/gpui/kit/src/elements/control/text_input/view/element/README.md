# element

## Qui fait quoi

- `content.rs` : `TextElement` et ce qu'il montre : le texte ou le texte indicatif, souligné pendant la saisie composée, et le défilement qui garde le curseur visible.
- `paint.rs` : la mesure, le placement et le dessin. La hauteur suit les lignes jusqu'au maximum du champ ; le curseur ne clignote pas.
- `float.rs` : une vue que le propriétaire du champ accroche au-dessus d'un octet du texte (la bulle des mots) ; placée au dessin, quand la mise en lignes du texte tapé est connue.
- `spans.rs` : les apparences que le propriétaire du champ pose sur des portions du texte (mise en forme, mentions).
