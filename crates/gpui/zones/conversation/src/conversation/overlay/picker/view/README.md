# view

- `render.rs` : le popout et son assemblage. Depuis le composeur, un popout encadré de 498 x 486.
  Pour une réaction, le cadre du web (`wrapper_-sZhZn`) : sans bord, une enveloppe de 504 px, un
  en-tête de 506 px qui déborde de 1 px à gauche (sa marge de -1 px) et un corps de 498 x 440 aux
  coins bas arrondis, cerné d'un anneau blanc à 8 % et d'une ombre de 12/24 px ; il reste à 12 px
  du bas de la fenêtre, comme sur le web.
- `parts.rs` : la colonne, la grille et le pied de chaque onglet ; la grille des GIF sur
  `--background-base-lower` (`container_rfDq2B` du web).
- `rail.rs` : la colonne des sections, copie de `categoryList_` du client web : fond
  `--background-base-lower` (`chat` du thème sans dégradé, `plain_theme`), cases de 32 px à 8 px
  d'écart (2 px sous Favoris), la case de la section visible sur `--background-base-low`
  (`card_rest`) avec la pastille blanche de 4 x 24 px au bord gauche. En bas, collé, le raccourci
  « Faire défiler jusqu'aux émojis Unicode » (48 px, filet `border_wash_color` à 20 % (`--border-normal`)) mène à la
  première section Unicode ; il n'a pas d'infobulle sur le web, seulement un `aria-label`.
- `chrome/` : les onglets, la recherche et le pied.
