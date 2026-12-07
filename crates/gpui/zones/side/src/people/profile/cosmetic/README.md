# cosmetic

L'effet de profil et le cadre d'un profil. La cadence, les mesures et le choix des images sont dans
`selixyyap-profile` (`crates/common/profile/src/cosmetic/`), les mêmes que ceux du cœur.

## Qui fait quoi

- `run.rs` : `Run`, l'effet en cours sur une fiche (l'instant d'ouverture), et `arm`, le minuteur qui
  réveille la fenêtre à l'instant du prochain changement.
- `effect.rs` : `effect_overlay`, les couches de l'effet dues à cet instant, posées par-dessus la fiche ;
  `SHEET`, le groupe de la fiche, dont le survol estompe l'effet.
- `ground/` : le fond de la fiche, avec le dégradé du thème de profil (`wrap`, `popout_wrap`), le thème clair
  d'une carte claire (`profile_scope`) et la largeur du liseré (`edge`).
- `frame.rs` : `framed`, la carte entourée des couches de son cadre : celles de derrière, la carte, celles de devant ;
  `inset`, le panneau du MP entouré de son cadre, avec la place de ses débords autour ; `frame_layers`, les couches
  seules, que la fenêtre de profil pose autour d'elle (`Modal::decorate`).

## Comment

- L'horloge d'un effet part à la première image où toutes ses couches sont arrivées, avec le profil reçu.
  Un nouveau profil reçu la redémarre. Sans animation (`look.cosmetics.moving`), l'effet montre son image
  fixe et aucune horloge ne tourne.
- Chaque couche due passe par `moving` : elle ne demande une image que lorsque la sienne change. Un seul
  minuteur attend le prochain début ou la prochaine fin d'une couche (`wait_for_change`) ; quand rien ne
  change plus, il n'y en a plus. Une fiche fermée ne dessine plus rien, donc ne réarme rien.
- Le cadre est posé par le dessin de la carte : ses débords viennent des mesures de ce cadre dans la boutique,
  ramenées à la largeur de la fiche (`frame_overflow`) ; l'agrafe du haut dépasse de `top`, celle du bas de
  `bottom`, et les couches de `side` de chaque côté. Dans la fenêtre de profil, les couches commencent à
  `SPACE_LG` du bord, la marge de la fenêtre, et l'agrafe du bas n'est pas dessinée.
- Au survol de la fiche, l effet s estompe en 0,6 s (`transition: opacity 0.6s ease-in-out` de
  `.profileEffects_ZjcCyW`), sans que son horloge bouge.
