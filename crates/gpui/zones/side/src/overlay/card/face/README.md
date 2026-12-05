# face

La fiche d'une personne, comme le client web la dessine : le fond du thème de profil, la bannière,
l'avatar, la bulle de statut, le pseudonyme, l'identifiant et les pronoms, les badges, les amis et
serveurs en commun, la bio, les rôles et le bas de fiche.

## Qui fait quoi

- `card.rs` : `face`, l'assemblage de la fiche, et les actions qu'elle reçoit (`Acts`, `Foot`).
- `body.rs` : le pseudonyme, l'identifiant, les pronoms, les badges et les amis et serveurs en commun.
- `account/` : les blocs d'entrées de la carte du compte et le sous-menu du statut.
- `card.rs` porte aussi le champ « Envoyer un message à @… » et le bouton « Modifier le profil ».

## Comment

- Sur son propre profil, le bas de fiche est le bouton « Modifier le profil » et les amis et serveurs en commun sont absents.
- La carte ouverte par le panneau de compte (`ProfileView::account`) se pose au-dessus du panneau ; son bas de fiche (`Foot::Account`) est fait des blocs d'entrées du compte.
- Le style du pseudonyme joue en boucle tant que la fiche est ouverte, sans survol, comme le client web.
- Le champ de message ouvre la conversation privée ; il n'envoie rien.
- Un clic sur la bannière ou l'avatar ouvre la fiche complète depuis le popout.
