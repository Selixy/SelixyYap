# frame

## Qui fait quoi

- `layers.rs` : `FrameKind`, `FrameAnchor`, `FrameSlot` et `frame_slots`, les couches d'un cadre telles que la fenêtre les dessine.
- `overflow.rs` : `FrameOverflow` et `frame_overflow`, de combien le cadre déborde de la fiche en haut, sur les côtés et en bas, à la largeur de la fiche.
- `size.rs` : la hauteur d'une couche à la largeur du cadre (`layer_height`) et la hauteur de fenêtre qui lui laisse place (`room_for_frame`).

## Comment

- Chaque cadre porte ses propres mesures, lues dans la boutique (`ProfileFrame` : `inner_width`, `overflow_top`, `overflow_bottom`, `overflow_horizontal`). Elles sont en pixels de l'image, pour une fiche large de `inner_width` : `frame_overflow` les ramène à la largeur de la fiche dessinée.
- Il n'y a donc plus de mesure commune à tous les cadres : deux cadres de la boutique n'ont pas les mêmes débords.
