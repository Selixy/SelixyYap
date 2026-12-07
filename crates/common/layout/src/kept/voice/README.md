# voice

## Qui fait quoi

- `base.rs` : `Voice`, `InputProfile`, `InputMode` et `choose_profile`, les préréglages du micro, ceux du client web (Studio : seuil de -84 dBFS, `STUDIO_SENSITIVITY`). `input_sensitivity` est en dBFS, de -100 à 0, `push_to_talk_release_delay` en millisecondes, les volumes sont des pourcentages de curseur de 0 à 200.
- `apply.rs` : ce que le cœur reçoit à l'ouverture de la fenêtre (`apply`, `play_volumes`) et le gain des sons.
- `held.rs` : pour les tests, `hold_volumes` réserve les volumes du processus tant que sa valeur vit.
