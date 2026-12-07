# items

- `build.rs` : les groupes de choix de la portée du menu, séparés par un trait, dans l'ordre de Discord. Le menu d'une personne ouvert dans son propre MP (son pseudo dans le fil) est celui de la ligne du MP, comme sur le client Discord. Le menu de la cloche (`bell`) montre « Rendre le salon muet », un trait, puis les niveaux de notification en boutons radio dans le menu même, sur `BELL_MENU_WIDTH` (320 px) de large, comme le client web.
- `entry/` : une entrée : son libellé, son icône, son état et ce qu'un clic envoie ; voir son `README.md`.
- `nested/` : les sous-menus (durées de sourdine, niveaux de notification, serveurs où inviter, rôles, infos du serveur à copier) ; voir son `README.md`.
- « Rôles » d'un membre s'appelle « Rôle » quand son sous-menu n'a qu'une entrée, et disparaît quand il n'en a aucune, comme le client web (message `PCs0oo`, compté sur les entrées montrées : tous les rôles attribuables pour qui gère les rôles, sinon ceux du membre).
- `click.rs` : les clics qui envoient une action au cœur (`performing` : le choix passé à `act::perform`).
