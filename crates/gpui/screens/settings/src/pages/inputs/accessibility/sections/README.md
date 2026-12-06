# sections

Les sections de la page Accessibilité, une par fichier.

## Qui fait quoi

- `mod.rs` : `with_preview`, qui pose l'aperçu au-dessus d'une section, et `preview`, qui prépare l'aperçu avec le nom du compte.
- `display.rs` : Lisibilité du texte (taille du texte, liens soulignés, styles de pseudonymes) et Densité visuelle (densité de l'interface, affichage des messages, espacement des groupes).
- `colour.rs` : Couleur et contraste (saturation, contraste élevé, curseur de la Boutique, couleurs de rôle, messages officiels, indicateurs).
- `motion.rs` : Mouvement réduit, avec les réglages qui existent déjà (mouvement réduit, GIF, émojis, autocollants) et les lignes du client web (synchronisation, durée des notifications).
- `audio.rs` : Audio et lecteur d'écran (vitesse de la synthèse vocale, descriptions d'image, ancienne zone de saisie).

## Pourquoi

Le client web range ses réglages par titre de section ; chaque fichier suit un titre, et la page les réunit dans une colonne.
