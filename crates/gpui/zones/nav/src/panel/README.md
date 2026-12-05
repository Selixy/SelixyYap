# panel

`AccountPanel` : la carte du compte, posée au bas du rail et de la barre latérale.

## Qui fait quoi

- `account.rs` : le nom, le statut, la ligne d'activité et l'identifiant tirés de l'état.
- Au survol de l'avatar ou du pseudo, et tant que la carte du compte est ouverte, la seconde ligne
  montre l'identifiant à la place du statut et le style du pseudo joue en boucle, comme Discord.
- `controls.rs` : le micro, le casque (rouges quand ils sont coupés), leurs périphériques (chevron à 1 px du bouton, comme `buttonChevron`), les réglages et la reconnexion.
- `view.rs` : le panneau « Voix connectée » au-dessus de la carte, son avatar à pastille de statut, ses deux lignes (le pseudo prend le style du profil du compte quand il est chargé), un clic sur l'avatar ou le pseudo ouvre la carte du compte (`Action::OpenAccountCard`), et ses boutons (le nom s'arrête 4 px avant eux plus l'écart, le dernier à 12 px du bord, comme `accountPopoutButtonWrapper`) ; elle fixe sa
  place et sa largeur, que son parent positionne.
