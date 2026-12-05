# window

La fenêtre vue du système.

## Qui fait quoi

- `close.rs` : `closing`, qui décide à la fermeture de rester dans la barre système (réglage
  « fermer dans la barre » et icône présente) ou de quitter ; puis la fenêtre oubliée et la mémoire
  rendue.
- `place.rs` : `follow_bounds` garde la taille, l'état agrandi et, sous Windows, la place dans
  `layout.json` ; `put_kept` remet la place sous Windows.
