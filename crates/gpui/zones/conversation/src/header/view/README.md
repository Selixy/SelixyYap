# view

## Qui fait quoi

- `bar.rs` : la `HeaderBar` : avatar ou icône, nom, sujet.
- `tools.rs` : les boutons des fils, de la cloche, des épinglés et des membres, et le champ de
  recherche avec sa croix quand il contient du texte. La cloche retient son coin bas droit, descendu
  jusqu'au bas de l'en-tête, où son menu s'aligne à droite comme dans le client web. Les boutons
  des fils et des épinglés retiennent le leur dans `HeaderAnchors`, pour leur popout. Le champ
  de recherche a 4 px de marge à gauche en plus de l'écart de 8 px entre les outils
  (`search_bWCaDq` du web) : sans elle, tous les boutons glissaient de 4 px vers la droite.
- `corner.rs` : `cornered`, qui retient le coin bas droit d'un bouton à chaque dessin, et
  `popout_shift`, le décalage d'un popout : 8 px sous le bouton, comme le web, moins le bord, que le
  web trace en anneau autour du rectangle aligné sur le bouton (+1 px à droite, −1 px en haut)
  alors que le kit le trace dans la boîte. Avant, le popout suivait la souris (+16 px).
- `filters/` : le panneau sous le champ de recherche tant qu'il est actif : les filtres quand il
  est vide, la liste des personnes après « de: ».
