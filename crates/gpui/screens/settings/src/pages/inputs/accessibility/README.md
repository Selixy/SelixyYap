# accessibility

La page Accessibilité des réglages utilisateur, dans la colonne de contenu du client web : l'aperçu, puis les sections Lisibilité du texte, Densité visuelle, Couleur et contraste, Paramètres connexes, Mouvement réduit et Audio et lecteur d'écran.

## Qui fait quoi

- `mod.rs` : déclare les fichiers et réexporte `accessibility_sections`.
- `page.rs` : `accessibility_sections`, qui assemble les sections dans une seule colonne, et le bloc Paramètres connexes.
- `sections/` : une section par fichier (voir son README).
- `widgets/` : les briques réutilisées par les sections (curseur à repères, ligne de champ, interrupteur, choix et liste déroulante).

## Comment

Chaque section est une fonction qui renvoie un élément ; les textes passent par `tr("clé")`. Les réglages qui existent dans l'état (mouvement réduit, animation des GIF et des émojis, animation des autocollants) gardent leurs actions. Les autres lignes sont affichées sans action : elles montrent la valeur du client web et ne changent aucun réglage.

## Pourquoi

Une page par dossier de réglages, comme dans le client web : la colonne de 696 px, les titres de 24 px, les lignes espacées de 24 px et les textes descriptifs en dessous. L'aperçu se répète en tête des sections Lisibilité, Densité et Couleur, comme sur le web.
