# view

## Qui fait quoi

- `members.rs` : `Members`, son état (`ListState`, dépliage Activité et minuterie d'une minute), la préférence qui masque la liste, le profil demandé au cœur.
- `render.rs` : le choix entre la liste, le profil et rien. Pour le profil d'un MP, il construit la « Collection
  de jeux » (`game_collection` de la carte), dont un clic ouvre la fiche complète sur l'onglet des widgets.
- `settings.rs` : le menu de la roue dentée du panneau Activité, ouvert sous elle et aligné sur son bord droit comme dans le client web ; il porte « À propos de l'activité récente », qui ouvre la fenêtre d'explication (`Action::ActivityAbout`), puis la case « Masquer les cartes d'Activité » (`Action::ActivityCardsHidden`).
- `list.rs` : le texte d'attente ou de vide, et la liste virtualisée mixant en-tête et cartes d'activité puis groupes et membres.

## Comment

Le cœur envoie les membres à l'ouverture d'un salon, ainsi que le flux d'activité filtré (`activity_feed` + `activity_people`). Les images demandées par les lignes arrivent par `Session::sync_later`.
