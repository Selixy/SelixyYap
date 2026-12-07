# blocks

Un bloc du corps : texte, titre, sous-texte, code ou citation.

## Qui fait quoi

- `part.rs` : `Page` (ce que partagent les blocs d'un corps), la taille et l'encre de chaque forme, ses marges, et la queue sur sa propre ligne quand le corps ne finit pas par du texte.
- `quote.rs` : la barre d'une citation et ses retraits.
- `code.rs` : la boîte d'un bloc de code et son icône de copie de 16 px, montrée au survol à 8 px du haut et 4 px du bord, sans fond ni bulle (`.codeActions_ku1OHH`, mesuré sur le web).
