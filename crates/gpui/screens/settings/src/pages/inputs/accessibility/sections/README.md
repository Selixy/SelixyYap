# sections

Les sections de la page Accessibilité, une par fichier.

## Qui fait quoi

- `mod.rs` : déclare les sections.
- `display.rs` : Lisibilité du texte (taille du texte, liens soulignés, styles de pseudonymes) et Densité visuelle (densité de l'interface, affichage des messages, espacement des groupes).
- `colour.rs` : Couleur et contraste (saturation, contraste élevé, curseur de la Boutique, couleurs de rôle, messages officiels, indicateurs), puis le bloc Paramètres connexes reçu de la page, dans la même section comme sur le web.
- `motion.rs` : Mouvement réduit, avec les réglages qui existent déjà (mouvement réduit, GIF, émojis, autocollants) et les lignes du client web (synchronisation, durée des notifications).
- `audio.rs` : Audio et lecteur d'écran (vitesse de la synthèse vocale, descriptions d'image, ancienne zone de saisie).

## Pourquoi

Le client web range ses réglages par titre de section ; chaque fichier suit un titre, et chaque section est une entrée de la page, que la navigation atteint par sa sous-section.
