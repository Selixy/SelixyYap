# field

## Qui fait quoi

- `render.rs` : le cadre, ses actions ; sans `bare`, le fond et le bord d'un champ, qui prend l'accent quand il a le focus ;
  `small`, la taille « sm » du client web (32 px de haut, texte de 14 px, case d'icône de 22 px) ;
  `sunken`, le champ des pages de réglages, dessiné avec le thème plat (`plain_theme`) comme ces pages,
  qui ne montrent pas le dégradé du thème client : fond `--input-background-default` translucide, bord
  `--input-border-default`.
  Un champ avec une icône de tête (`leading`, hors `sunken`) est le champ de recherche du client web
  (`container_0PLWhS`, mesuré dans le panneau des fils et le sélecteur d'émojis) : fond creusé du
  thème (`sunken`, le noir à 12 % teinté du dégradé), bord `border_wash_color` à 20 % (`--border-normal`) hors focus, et
  aucune marge verticale : la case d'icône (30 px, ou 22 px en « sm ») est centrée dans les 40 px
  (ou 32 px) du champ.
- `lead.rs` : `leading`, l'icône en tête du champ, dans sa case.
- `pointer.rs` : clic pour placer le curseur (Maj pour étendre), double clic sur un mot, triple clic pour tout, glisser pour sélectionner.
