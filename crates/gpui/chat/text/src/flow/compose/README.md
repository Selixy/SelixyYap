# compose

Les passages d'un bloc, prêts à dessiner.

## Qui fait quoi

- `composed.rs` : `Composed`, le texte d'un bloc et ses styles, passage par passage.
- `span.rs` : `Span`, une zone cliquable, à fond ou soulignable au survol.
- `inset.rs` : `Inset`, la place réservée à un émoji personnalisé ou à la queue.
- `place.rs` : `push_place`, la place d'une icône de pastille de salon, faite de points et d'apostrophes invisibles au plus près de sa largeur (ce sont des caractères de mot : l'icône ne se sépare pas du nom qui la suit).
