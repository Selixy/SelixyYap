# active

La colonne « En ligne » : le titre, une carte par ami connecté qui a une activité en cours, ou l'état calme de Discord quand personne n'en a.

## Qui fait quoi

- `mod.rs` : la colonne, son titre, la liste défilante des cartes et l'état calme.
- `card/` : une carte (`Card` du kit) : l'en-tête de l'ami (`head.rs`), la section (`game.rs`) : un jeu (icône, nom, nombre de joueurs) ou, pour une écoute, la pochette avec sa pastille, le titre et l'artiste, sans nombre de joueurs ; l'en-tête d'une écoute dit « Écoute » et le nom de l'application, sans l'icône à droite, l'icône du jeu et le compte des joueurs (`art.rs`).
- `time.rs` : le temps écoulé depuis le début de l'activité, dans la plus grande unité.

## Pourquoi

Même colonne que le client web de Discord : 30 % de la page, entre 360 et 420 px, mêmes mesures, mêmes variables de couleur (`--background-base-low` au repos, `--background-surface-higher` au survol, `--background-mod-muted` pour l'en-tête, `--border-subtle` pour les traits), donc la carte suit le thème client comme le web.
