# preview

L'aperçu d'une conversation : `ChatPreview`, la boîte que les réglages montrent pour voir l'effet d'un choix d'affichage.

## Qui fait quoi

- `mod.rs` : déclare les fichiers et réexporte `ChatPreview`.
- `view.rs` : `ChatPreview`, ses champs (nom, heure, deux messages, lien, bouton, deux compteurs de réactions) et son rendu, qui pose les éléments dans la boîte.
- `parts.rs` : l'en-tête d'un message (nom et heure), l'avatar, le texte, le texte avec lien et le bouton.
- `reactions.rs` : les deux pastilles de réaction.
- `avatars.rs` : la pile de trois avatars à droite.

## Comment

L'appelant fournit des textes déjà traduits (`SharedString`) et les couleurs viennent du thème : rien n'est écrit en dur dans les pages. Les mesures de la boîte (hauteur, positions des messages, du bouton et des avatars) sont des constantes nommées en tête de chaque fichier, relevées sur le client web.

## Pourquoi

Les réglages d'accessibilité et d'apparence montrent le même aperçu ; le dessiner une fois dans le kit évite de le recopier dans chaque page.
