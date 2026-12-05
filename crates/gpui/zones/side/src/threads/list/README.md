# list

La liste des fils d'un salon, dans un popout sous l'en-tête, tant que le cœur la montre
(`ShowThreads`). Échap et un clic hors de l'en-tête envoient `ShowThreads(false)`.
Un clic ouvre le fil en plein salon, avec Maj à côté. La fin de la liste qui approche
demande la suite (`MoreThreads`).

## Qui fait quoi

- `state.rs` : `Threads`, ses rangées suivies du cœur (sections ou résultats), sa recherche et
  sa place à l'écran (`set_top`).
- `view.rs` : le popout, son en-tête (titre, recherche, « Créer »), son vide et sa liste
  virtualisée.
- `card.rs` : la carte d'un fil : nom, dernier message ou « Commencé par », heure et membres.
