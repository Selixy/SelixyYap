# account

Le bas de la carte du compte, recopié du client web : deux blocs d'entrées (`MenuOverlay` du kit) sous la bio, et le sous-menu du statut.

## Qui fait quoi

- `menus.rs` : `account_menus`, le premier bloc (« Modifier le profil », le statut avec sa pastille et son chevron) et le second (« Changer de compte » et son chevron, « Copier l'identifiant de l'utilisateur »).
- `switch.rs` : `switch_menu`, le sous-menu de « Changer de compte » : les comptes enregistrés (avatar, pseudo, le compte actif coché), un trait, « Gérer les comptes ». Le compte actif y est marqué d'une pastille ronde cochée, juste après le pseudo, au lieu de la case carrée des autres menus : c'est une exception du Discord d'origine, recopiée telle quelle.
- `games.rs` : `game_collection`, le bloc « Collection de jeux » : les jeux des widgets du profil, chacun une fois, trois icônes puis une quatrième assombrie portant « +N » pour les suivants. Le panneau du profil d'un MP le montre aussi (`people/members/view/render.rs`) : chacun lui passe la taille du libellé (12 px sur la carte, 14 px dans le panneau, comme le web) et ce qu'un clic ouvre.
- `status.rs` : `StatusMenu`, l'état des deux sous-menus (`Submenu` : statut ou comptes, un seul ouvert à la fois), et `status_menu`, le sous-menu lui-même : En ligne, un trait, Inactif, Ne pas déranger et Invisible avec leur description ; ces trois-là ouvrent les durées (15 minutes, 1, 8 et 24 heures, 3 jours, pour toujours).

## Comment

- Survoler l'entrée du statut ouvre le sous-menu à droite de la carte, aligné sur l'entrée ; survoler une autre entrée le ferme. La pastille de l'entrée note où elle est dessinée, et le sous-menu se place d'après elle.
- Un statut choisi envoie `SetStatus` et ferme la carte ; « Modifier le profil » ferme la carte et ouvre l'éditeur (`EditProfile`) ; copier l'identifiant le met dans le presse-papiers et ferme la carte.
- Un clic dans le sous-menu ne compte pas comme un clic hors de la carte (la carte lit où le sous-menu est dessiné).
- Une durée envoie `SetStatusFor`, qui écrit `status_expires_at_ms` dans les réglages ; « Pour toujours » envoie `SetStatus`.
- La carte demande au cœur les noms et icônes des jeux de ses widgets en s'ouvrant ; un clic sur la collection ouvre la fiche complète sur l'onglet des widgets (`account_foot` lui passe `EnlargeProfile` puis `OpenProfileTab`).
- Les entrées du web absentes du cœur ne sont pas dessinées : Badges et Orbs.
- Survoler « Changer de compte » ouvre son sous-menu au même endroit que celui du statut ; un compte choisi ferme la carte et bascule la session sur lui (`SwitchDiscordAccount`), « Gérer les comptes » ferme la carte et ouvre la fenêtre des comptes (`ManageDiscordAccounts`).
