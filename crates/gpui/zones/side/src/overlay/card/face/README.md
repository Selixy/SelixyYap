# face

La fiche d'une personne, comme le client web la dessine : le fond du thème de profil, la bannière,
l'avatar, la bulle de statut, le pseudonyme, l'identifiant et les pronoms, les badges, les amis et
serveurs en commun, la bio, les rôles et le bas de fiche.

## Qui fait quoi

- `card.rs` : `face`, l'assemblage de la fiche, et les actions qu'elle reçoit (`Acts`).
- Les « Connexions » (`sheet/sections`) ne sont que dans la modale, après les rôles.
- `since.rs` : `friends_since`, la date « Ami(e)s depuis le » que la modale montre sous « Membre depuis » ; elle vient de la liste d'amis, absente pour qui n'est pas ami.
- `body.rs` : le pseudonyme, l'identifiant, les pronoms, les badges et les amis et serveurs en commun (le bloc `mutuals` du panneau).
- La carte d'une autre personne montre la « Collection de jeux » en 12 px au-dessus du champ de message.
- `account/` : les blocs d'entrées de la carte du compte et le sous-menu du statut.
- `foot.rs` : le bas de fiche (`Foot`) : champ « Envoyer un message à @… » sur la carte, bouton « Envoyer un message » sous l'identité dans la modale, où les amis et serveurs en commun sont des onglets, et bouton « Modifier le profil ».

## Comment

- Sur son propre profil, le bas de fiche est le bouton « Modifier le profil » et les amis et serveurs en commun sont absents.
- La carte ouverte par le panneau de compte (`ProfileView::account`) se pose au-dessus du panneau ; son bas de fiche (`Foot::Account`) est fait des blocs d'entrées du compte.
- Le style du pseudonyme joue en boucle tant que la fiche est ouverte, sans survol, comme le client web.
- Le champ de message ouvre la conversation privée ; il n'envoie rien.
- Un clic sur la bannière ou l'avatar ouvre la fiche complète depuis le popout.
