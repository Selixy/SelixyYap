# list

La liste des fils d'un salon, dans un popout sous l'en-tête, tant que le cœur la montre
(`ShowThreads`). Échap et un clic hors de l'en-tête envoient `ShowThreads(false)`.
Un clic ouvre le fil en plein salon, avec Maj à côté. La fin de la liste qui approche
demande la suite (`MoreThreads`).

## Qui fait quoi

- `state.rs` : `Threads`, ses rangées suivies du cœur (sections ou résultats), sa recherche et
  sa place à l'écran (`set_place` : le haut de l'en-tête et le coin du bouton des fils).
- `view.rs` : le popout, son en-tête (titre, recherche, « Créer ») et sa liste virtualisée.
  Il fait au moins 49 + 400 px de haut, comme sur le web : l'en-tête puis la liste de 400 px.
- `empty.rs` : l'état vide, copie de `container_0FCMV2` : titre de 24 px, explication de
  16 px et bouton « Créer un fil » quand on peut créer un fil. Marges de 32 px en haut et en
  bas, de 48 px sur les côtés : le texte tient en 384 px, comme sur le web. Le dessin de Discord est
  remplacé par l'icône des fils dans le même emplacement de 144 px.
- `card.rs` : la carte d'un fil : nom, dernier message ou « Commencé par », heure et membres.
