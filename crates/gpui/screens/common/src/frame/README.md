# frame

## Qui fait quoi

- `sheet/` : `Sheet`, la couche plein écran des réglages d'un serveur (voir son README).
- `nav.rs` : les titres, le séparateur et la page de navigation (`nav_page`, ou `nav_page_with` pour y ajouter une icône) ; la ligne est un `NavItem` du kit, suivie de 4 px comme sur le web ; le séparateur a 8 px de marge de chaque côté et les titres collent à la page qui suit.
- `menu/` : la liste déroulante.
- `confirm.rs` : `Confirm`, la boîte de confirmation (titre, question, « Annuler » et la réponse). `view` est celle des réglages d'un serveur : la question dans le corps, des boutons de 32 px à droite, chaque réponse envoie une action du cœur. `answered` est la boîte de confirmation du web de Discord, relevée sur la Déconnexion des réglages utilisateur : 360 px, la question en sous-titre, deux boutons de 36 px qui se partagent la largeur ; elle prend les deux réponses toutes faites (la Déconnexion ferme sa boîte sans passer par le cœur).
