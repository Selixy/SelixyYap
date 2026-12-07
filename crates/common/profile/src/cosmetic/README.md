# cosmetic

- Qui : ce que la fenêtre lit de l'effet, du cadre et de la plaque d'un profil, sans rien dessiner.
- Comment : l'horloge de l'effet est en millisecondes depuis l'ouverture de la fiche ; chaque fenêtre la
  lit, dessine ce qui se montre et demande un réveil à l'instant du prochain changement.

## Qui fait quoi

- `clock/` : `layer_shown`, `next_change`, `time_of`, `wait_for_change`, `layer_origin` (l'instant où la ronde de la couche a commencé), `INTRO` et `EFFECT_FADED`, la cadence des couches d'un effet.
- `worn.rs` : `worn_effect`, `worn_effect_shared`, `effect_pictures`, ce qu'un profil porte et les images qui vont avec.
- `frame/` : les couches du cadre (`frame_slots`), leurs débords à la largeur de la fiche (`frame_overflow`), la hauteur d'une couche (`layer_height`) et la place qu'il faut (`room_for_frame`).
- `light.rs` : `light_profile`, la fiche passe en thème clair quand sa couleur primaire est claire (clarté perçue de 0,5 ou plus), comme le web.
- `plate.rs` : `plate_color`, la couleur de la plaque selon le thème, `plate_ramp` et `account_ramp`, sa force de gauche à droite, `plate_end`, sa force à droite selon la ligne.
