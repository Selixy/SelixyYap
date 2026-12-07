# stuff

Les onglets « Activité » et « Liste de souhaits » de la fenêtre de profil.

## Qui fait quoi

- `recent.rs` : `activity`, le titre « Activité récente » et une carte par entrée.
- `since.rs` : l'âge d'une entrée, dans les textes courts du client web (« Il y a 2h »).
- `wishlist.rs` : la grille de la liste de souhaits.
- `empty.rs` : la phrase d'un onglet vide.

## Comment

- Mesures relevées sur le web : carte de 84 px, marge de 12, image de 60, nom 14/600, ligne de 12 px avec la
  manette pour un jeu.
- L'âge est calculé au rendu, sans minuterie. Au-delà de 30 jours il se compte en mois (seuil supposé : le web
  n'a pas de texte court en semaines).
- Non repris : la série de jours consécutifs, le menu « ⋯ » d'une carte.
