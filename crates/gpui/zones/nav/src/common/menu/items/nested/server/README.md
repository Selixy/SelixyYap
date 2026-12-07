# server

## Qui fait quoi

- `moves.rs` : « Déplacer vers… » (dossiers, puis premier et dernier), d’après `server_moves` du cœur ;
  chaque entrée envoie `Action::MoveServer`, une destination absente est grisée.
- `pages.rs` : `settings_pages`, le sous-menu « Paramètres du serveur » du menu de l'icône d'un
  serveur : les pages des réglages que ce compte peut ouvrir (`settings_sections`, l'ordre de la
  barre des réglages), avec leurs libellés (`section_label`). Un clic ouvre les réglages sur la
  page ; un clic sur l'entrée elle-même les ouvre sur la première, et ferme le menu.
- `copy.rs` : `server_info`, le sous-menu « Copier les infos du serveur » des menus de l'icône
  et de l'en-tête d'un serveur : l'identifiant du serveur, puis le lien de l'image de son icône quand il en a une.
  Les deux copient dans le presse-papiers sans passer par le cœur, comme « Copier l'identifiant ».

## Pourquoi

Le client web (morceau `b78d4e13c8560a35`, entrée `guild-settings`) bâtit ce sous-menu avec les
sections de la barre des réglages (`generateSections`), sans titres, séparateurs ni « Supprimer le
serveur ». Les pages que nous n'avons pas (Tag du serveur, Soundboard, Modèle de serveur…) n'y
sont donc pas.

Le client web range la copie de l'identifiant du serveur dans ce sous-menu, sur le menu de l'icône
et sur celui de l'en-tête du serveur (qui lui met l'icône d'information). Le lien copié est celui de l'icône que le cœur garde (`ChatServer::icon`, taille 128) : le
lien exact que copie le client web n'a pas pu être relevé.
