# view

- Qui : la fiche et le panneau du profil (`mod.rs`) et ce qui décide de leur allure, `SheetLook` (`look.rs`). Le panneau
  est entouré du cadre du profil (`inset`) et s'élargit de ses débords ; il reçoit la « Collection de jeux » toute
  faite et la pose après « Membre depuis ».
- `buttons.rs` : `banner_buttons`, les deux ronds en haut à droite de la bannière du panneau. L'état d'amitié : ajouter un ami ou accepter la demande envoie l'action ; un ami ouvre le menu « Retirer l'ami », une demande envoyée ouvre le menu « Annuler la demande d'ami ». « Plus » ouvre le menu de la personne. Les menus s'ouvrent sous le rond, par un événement `ChatEvent::ProfileMenu` que la conversation affiche (`profile_menu` de la navigation) : l'angle du rond est mesuré à chaque rendu par un `canvas`.
