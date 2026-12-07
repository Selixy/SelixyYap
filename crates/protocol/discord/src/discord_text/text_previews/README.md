# text_previews

Le début des fichiers texte joints.

## Qui fait quoi

- `cache.rs` : `TextCache`, les débuts gardés pour tous les salons, 1 Mio au
  plus ; le plus ancien part d'abord.
- `state.rs` : pour un salon ouvert, l'état d'une pièce jointe.
- `fetch.rs` : le
  téléchargement et son arrivée.
- `tests.rs` : la limite du cache.

## Pourquoi

- Seuls les fichiers des messages en vue se téléchargent, une fois chacun.
- Un échec n'est gardé que tant que le message reste en vue ; il montre la
  carte de fichier.
