# entry

Une entrée de menu, construite pour un choix (`MenuChoice`) du cœur, dans une portée (`Scope`).

- `label.rs` : `labelled` donne l'entrée nue : son libellé (le nom de la personne dans « Rendre muet
  @nom », mis en gras ; « Rôle » ou « Rôles » ; « Créer un salon vocal » dans un salon vocal…), son
  icône, son sous-libellé et son état « danger ».
- `wire.rs` : `entry` ajoute ce que fait l'entrée : son sous-menu (serveurs où inviter, rôles,
  infos du serveur, pages des réglages), puis `notifying` les sourdines et niveaux de
  notification, puis `switching` les cases à cocher (masquer les salons muets, montrer tous les
  salons) ; toute autre entrée passe son choix à `act::perform` au clic.

Le découpage en trois fonctions suit la limite de 50 lignes par fonction : l'ordre des branches
n'a pas d'effet, chaque choix n'en atteint qu'une.
