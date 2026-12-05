# voice

## Qui fait quoi

- `change.rs` : `VoiceChange`, et les listes offertes (`SUPPRESSORS`, `STRENGTHS`, `SOUNDS`).
- `apply.rs` : `Desk::voice`, les réglages du micro, du profil d'entrée et des sons activés.
- `levels.rs` : les curseurs (volumes, sensibilité, délai du push-to-talk), l'écoute d'un son, et
  les clés qu'un profil d'entrée écrit.
- `volume.rs` : `set_volume` et `set_sound_volume`, qui posent un volume dans le layout, pour
  `Desk` et pour la fenêtre GPUI.

## Utilisation

Un curseur envoie `done` à `false` tant qu'il glisse : la valeur s'applique sans s'écrire.
