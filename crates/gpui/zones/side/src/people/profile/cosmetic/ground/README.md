# ground

Le fond d'une fiche de profil, avec ou sans thème de profil.

## Qui fait quoi

- `scope.rs` : `profile_scope`, le thème clair de Discord posé le temps de construire une carte claire (couleur
  primaire claire, `light_profile`) ; `edge`, la largeur que le liseré du thème ajoute.
- `wrap.rs` : `wrap` (panneau latéral, toujours sombre comme le web) `popout_wrap` (carte au clic) et `modal_wrap` (fenêtre de
  profil, sans liseré), la fiche
  posée sur son fond : la couleur `raised` sans thème ; avec un thème, le liseré de 2 px, le fond des deux
  couleurs et le voile noir, ou blanc sur une carte claire.

## Comment

- Le fond du thème suit le web : la couleur du haut derrière la bannière, un dégradé, puis la couleur du bas
  derrière le pied du panneau (`PROFILE_SIDEBAR_FOOTER`). La carte flottante n'a pas de pied : le dégradé va
  jusqu'en bas.
