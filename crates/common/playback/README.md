# playback

- Qui : la lecture de ce que portent les messages et les appels : vidéos (`video`, `video_player`, `playback`, `still`), messages vocaux (`voice_message`), stickers Lottie (`lottie`), extraits (`clip`), le processus de diffusion et de lecture (`stream_worker`), le travailleur de décodage confiné (`sandbox`), le son (`audio_io`, `stream_audio`, `volume`), le journal (`logging`), et `moving`, qui donne au modèle de quoi lire stickers et vidéos.
- Comment : `selixyyap-core` la réexporte sous ses anciens chemins (`selixyyap_core::video`…). La feature `discord` ajoute la lecture vidéo et Lottie.
