# media

- `devices.rs` : les lignes de la liste des micros et des sorties.
- `wake.rs` : `watch_frames`, un réveil à chaque image vidéo.
- `share/` : le partage d'écran.

## `watch_frames`

Pose `picture::set_frame_wake`, qui ne se pose qu'une fois par programme : tout ce qui attend des
images dans un même programme passe par cette fonction.
