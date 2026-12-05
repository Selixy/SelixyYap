# element

## Qui fait quoi

- `content.rs` : `TextElement` et ce qu'il montre : le texte ou le texte indicatif, souligné pendant la saisie composée, et le défilement qui garde le curseur visible.
- `paint.rs` : la mesure, le placement et le dessin. La hauteur suit les lignes jusqu'au maximum du champ ; le curseur ne clignote pas.
