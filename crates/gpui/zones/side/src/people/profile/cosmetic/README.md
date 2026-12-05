# cosmetic

L'effet de profil et le cadre d'un profil. La cadence, les mesures et le choix des images sont dans
`selixyyap-profile` (`crates/common/profile/src/cosmetic/`), les mêmes que ceux du cœur.

## Qui fait quoi

- `run.rs` : `Run`, l'effet en cours sur une fiche (l'instant d'ouverture), et `arm`, le minuteur qui
  réveille la fenêtre à l'instant du prochain changement.
- `effect.rs` : `effect_overlay`, les couches de l'effet dues à cet instant, posées par-dessus la fiche ;
  `SHEET`, le groupe de la fiche, dont le survol estompe l'effet.
- `ground.rs` : `wrap` (panneau latéral, toujours sombre comme le web) et `popout_wrap` (carte au clic), le fond
  de la fiche avec le dégradé du thème de profil, son liseré de 2 px et son voile : noir, ou blanc quand la couleur
  primaire est claire (`light_profile`) ; `profile_scope` pose le thème clair de Discord le temps de construire une
  carte claire (texte noir) ; `edge`, la largeur que ce liseré ajoute.
- `frame.rs` : `framed`, la carte entourée des couches de son cadre : celles de derrière, la carte, celles de devant.

## Comment

- L'horloge d'un effet part à la première image où toutes ses couches sont arrivées, avec le profil reçu.
  Un nouveau profil reçu la redémarre. Sans animation (`look.cosmetics.moving`), l'effet montre son image
  fixe et aucune horloge ne tourne.
- Chaque couche due passe par `moving` : elle ne demande une image que lorsque la sienne change. Un seul
  minuteur attend le prochain début ou la prochaine fin d'une couche (`wait_for_change`) ; quand rien ne
  change plus, il n'y en a plus. Une fiche fermée ne dessine plus rien, donc ne réarme rien.
- Le cadre est posé par le dessin de la carte : 12 px au-delà de ses côtés, ses agrafes, rails et bordures
  placés comme Discord les place.
