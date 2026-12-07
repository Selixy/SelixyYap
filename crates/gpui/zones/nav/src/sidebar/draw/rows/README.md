# rows

## Qui fait quoi

- `line.rs` : le dessin d'une ligne (un écart de `ROW_GAP` dessus et dessous, sauf la ligne « Messages privés », un `h2` sans marge chez Discord), les titres (avec le « + » de création de salon quand les droits le permettent ; un clic droit ouvre le menu de la catégorie) et la liste vide.
- `top/` : les entrées du haut (Amis dans l'application ; Ton Nitro, Boutique et Quêtes dans le navigateur ; en tête d'un serveur « Événements », « Salons et rôles » ou « Chercher des salons », « Membres » et « Boosts de serveur »), la barre « Objectif de Boost » et la ligne « Messages privés » avec son bouton « + » (24 px dont 4 px en bas ; le « + » s'arrête 4 px avant la gouttière de 8 px de la barre de défilement). L'icône d'une entrée du haut est à 12 px de son texte sur l'accueil, à 8 px en tête d'un serveur, où l'encre au repos est celle des salons (`channel_text`, `--channels-default`) ; la ligne « Messages privés » aussi.
- `direct.rs` : une conversation privée : avatar, nom, sous-texte, croix de fermeture au survol ; la plaque n'apparaît qu'au survol et sur la ligne active.
- `channel/` : un salon et les personnes en vocal.
