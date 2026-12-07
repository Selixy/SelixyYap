# content_filter.rs

Les « Filtres de contenu sensible » du compte : `explicit_content_settings` (29, contenu sexuel mature) et
`gore_content_settings` (32, contenu violent) de `text_and_images`. Chacun a trois champs : serveurs (1),
MP des amis (2), MP d'autrui (3) ; valeurs Montrer (1), Flou (2), Bloquer (3).

Un champ absent prend la valeur que le client web calcule : selon l'âge, et pour le contenu sexuel selon
l'ancien filtre `explicit_content_filter` (19, « non amis » par défaut). Comme le web, une modification
réécrit les trois valeurs ensemble.

Non repris : le cas à part du web pour un compte marqué `SENSITIVE_CONTENT` et dont l'âge n'est pas vérifié
(nous ne lisons pas ce drapeau).
