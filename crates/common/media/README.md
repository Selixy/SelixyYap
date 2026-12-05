# media

- Qui : les images et leurs cadres (`picture`, `frames`), la caméra (`camera`, `device`), les codecs vidéo (`decode`, `encode`, avec Discord), la couleur dominante et la palette (`dominant_colour`, `colour_palette`). `native/` tient les shims C et C++, que `build.rs` compile contre l'archive libwebrtc, x264 et FFmpeg.
- Comment : `selixyyap-core` en dépend et la réexporte sous ses anciens chemins (`selixyyap_core::picture`…). La feature `discord` ajoute les codecs.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `build.rs`

Builds the Go Live codec shims, the GIF thumbnail encoder, the video file
reader and the cameras against the libvpx, FFmpeg, dav1d, libyuv and
WebRTC headers in the same libwebrtc archive webrtc-sys links, so they
match its code, and the H264 encoder against x264 (vendor/x264-src).
