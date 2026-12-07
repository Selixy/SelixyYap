# table

Le tableau des rôles de la page Rôles.

## Qui fait quoi

- `table.rs` : `table`, les en-têtes « Rôles – n » et « Membres », puis chaque ligne entre deux filets.
- `row.rs` : une ligne : poignée, bouclier à la couleur du rôle (ou son icône, ou son émoji), cadenas, nom, nombre de membres, puis « Modifier » et « Plus », boutons secondaires carrés de 40 px, icône de 20 px.
- `menu.rs` : le bouton « Plus » et son menu, comme sur le web : « Dupliquer le rôle » et « Copier l'identifiant du rôle » (mode développeur), un séparateur, « Supprimer » en rouge, chacun avec son icône. Un rôle verrouillé ou géré (rôle d'une application) n'a que la copie de l'identifiant ; sans mode développeur son bouton est grisé. « Voir le serveur depuis le Rôle » du web manque : le cœur ne sait pas montrer le serveur avec les permissions d'un rôle.
- `drag.rs` : la poignée, sa pastille de glissement et la cible de dépôt, qui envoient `RoleInput::Move`.

## Comment

Comme sur le web, les colonnes ont des largeurs fixes : nom 273 px, membres 112 px alignés à droite, boutons au bout de la ligne. La ligne déborde de 32 px à gauche pour la poignée et de 8 px à droite ; la poignée n'apparaît qu'au survol de la ligne. Elle n'existe que sans recherche, hors verrou et hors enregistrement.

Glisser une poignée sur une ligne la déplace à cette place.
