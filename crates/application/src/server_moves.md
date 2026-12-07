# `server_moves.rs`

« Déplacer vers… » du menu d'un serveur ou d'un dossier du rail, selon la règle du client web
(module 587369) : le déplacement lui-même reste `Action::MoveServer` (`server_order.rs`).

- `folders` : les dossiers du rail, pour un serveur seulement ; sans destination pour celui où il est.
- `out` : « Aucun dossier », qui pose le serveur juste après son dossier ; grisé hors dossier.
- `ends` : premier et dernier parmi ses voisins (ceux de son dossier, sinon le rail), grisé quand il
  y est déjà ; absent sans voisin.
