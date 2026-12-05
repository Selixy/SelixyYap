# bar

La barre de défilement : ce qui défile, la piste, la poignée et ses gestes.

## Qui fait quoi

- `source.rs` : `ScrollSource`, un `ScrollHandle` ou une `ListState` ; la distance parcourue, la
  distance cachée, le déplacement, et le gel des hauteurs d'une liste pendant un glisser.
- `from.rs` : les conversions depuis `ScrollHandle`, `ListState` et `UniformListScrollHandle`.
- `geometry.rs` : la piste (8 ou 16 px au bord droit) et la poignée (zone de prise et partie
  peinte, rentrée de son bord transparent).
- `paint.rs` : `paint_bar` peint la poignée et écoute la souris : survol (pour `ThinFade` et
  `AutoThemed`, dont la poignée ne se montre qu'au survol ou au glisser), prise de la poignée, clic
  dans la piste (une page), glisser et lâcher. `Grip` garde la prise et le survol d'une image à
  l'autre.
