# boost

La page des avantages de boost.

## Qui fait quoi

- `page.rs` : `boost_page`, la barre de progression et les deux fonds, séparés par un trait.
- `offers/` : la fenêtre des avantages et la page « En savoir plus ».
- `locked.rs` : l'aperçu verrouillé et sans image : le gris uni du web et son rond d'ajout d'image (blanc à 50 %). Un clic ouvre la fenêtre des avantages, comme sur le web. L'icône du web n'est pas un composant nommé que `scripts/fetch-logos` sait récupérer : notre icône d'image la remplace.
- `background/` : un fond (bannière ou fond d'invitation) : titre et niveau, descriptions (la seconde finit par « En savoir plus », l'article d'aide du web), « Importer un arrière-plan » (ou « Débloquer avec le boost » tant qu'il est verrouillé), « Supprimer » et aperçu à droite.  La marge à droite de la note recommandée de la seule bannière la fait couper après « 960 x 540 » comme le web, nos chiffres de police étant un peu plus étroits.
