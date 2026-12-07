# tile

## Qui fait quoi

- `cell.rs` : la tuile, sa barre à gauche (40 px choisie, 20 px au survol, 8 px non lue ; le bouton « Ajouter » n'en a pas au survol), son badge de mentions et son info-bulle ; `inset` est la marge de 4 px au-dessus et au-dessous d'une tuile dans un dossier ouvert.
- `row.rs` : une ligne de la liste, son clic et son clic droit ; le dossier ouvert et ses serveurs reposent sur un fond commun de 48 px de large à coins arrondis (`group_ground`).
- `home.rs` : le bouton des messages privés.
- `add.rs` : le bouton rond « Ajouter un serveur » après les serveurs, qui ouvre la boîte « Rejoindre un serveur ».
