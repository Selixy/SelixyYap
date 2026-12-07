# mark

La marque dans le coin d'un avatar.

## Qui fait quoi

- `frame.rs` : les éléments placés dans l'avatar, d'après les mesures de
  `selixyyap-look`.
- `status.rs` : `status_mark`, en ligne, inactif, occupé et hors ligne ;
  `presence_glyph`, la même pastille seule, sans anneau, devant une entrée de menu.
- `logo.rs` : `logo_mark`, le logo d'une messagerie à la place de la pastille,
  lu parmi les images récupérées (`fetched_file` du kit).

## Comment

La fenêtre donne au kit le dossier `logos/` des données (`set_fetched`). Sans
fichier `<messagerie>.svg` ou `.png`, la marque est l'initiale de la messagerie.
