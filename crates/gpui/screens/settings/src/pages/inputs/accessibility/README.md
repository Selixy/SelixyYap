# accessibility

La page Accessibilité des réglages utilisateur, dans la colonne de contenu du client web : l'aperçu collant, puis les cinq sections de la navigation, Lisibilité du texte, Densité visuelle, Couleur et contraste (qui finit par Paramètres connexes), Mouvement réduit et Audio et lecteur d'écran.

## Qui fait quoi

- `mod.rs` : déclare les fichiers et réexporte `accessibility_sections` et `accessibility_preview`.
- `page.rs` : `accessibility_sections`, une entrée par section (chacune est une sous-section de la navigation, séparée par le trait du cadre), et le bloc Paramètres connexes.
- `preview/` : l'aperçu, que le cadre garde collé en haut de la page (`SettingsWindow::pinned`).
- `sections/` : une section par fichier (voir son README).
- `widgets/` : les briques réutilisées par les sections (curseur à repères, ligne de champ, interrupteur, choix et liste déroulante).

## Comment

Chaque section est une fonction qui renvoie un élément ; les textes passent par `tr("clé")`. Les réglages qui existent dans l'état (mouvement réduit, animation des GIF et des émojis, animation des autocollants) gardent leurs actions. Les autres lignes sont affichées sans action : elles montrent la valeur du client web et ne changent aucun réglage.

## Pourquoi

Une page par dossier de réglages, comme dans le client web : la colonne de 696 px, les titres de 24 px, les lignes espacées de 24 px et les textes descriptifs en dessous. L'aperçu est collant sur le web (`position: sticky`) : il reste visible pendant tout le défilement, une seule fois.
