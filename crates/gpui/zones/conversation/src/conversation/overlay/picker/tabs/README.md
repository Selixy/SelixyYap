# tabs

- `grid.rs` : une tuile à sa place, la grille qui défile, la note, l'étoile et
  le titre de section, qui replie ou déplie la section d'un clic sur son chevron, comme Discord.
- `emoji/` : les emojis.
- `gifs.rs` : les GIF, les tuiles d'accueil et les suggestions. Le voile d'une tuile d'accueil
  est celui du web (`categoryFade_`) : `--background-scrim`, le noir teinté de `sunken` à 72 %, et
  pour Favoris `--background-brand` à 80 %. Au survol le web assombrit le dessous (`brightness(60%)`)
  et le floute, avec un bord `--border-strong` et des coins de 5 px : on garde le bord et les coins,
  et l'assombrissement devient un voile plus épais (1 − 0,6 × (1 − 0,72) ≈ 83 %, 88 % pour
  Favoris) ; le flou et l'ombre du texte ne sont pas reproduits.
- `stickers.rs` : les autocollants. Celui de l'aperçu (survolé, sinon le premier) a le fond
  `active` du thème, l'`inspectedIndicator_` du web (`--interactive-background-selected`) ;
  l'horloge des Fréquemment utilisés fait 24 px dans la colonne, 16 px dans un titre.
