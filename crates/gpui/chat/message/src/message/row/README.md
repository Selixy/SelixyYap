# row

## Qui fait quoi

- `message.rs` : `Message` et ses réglages : `grouped` (suite d'un même auteur), `fresh`
  (nouveau, pour la mise en avant d'une réponse), `replying` (message auquel on répond), `flash` (le numéro du saut qui vise ce message).
- `frame.rs` : la rangée (marge de début de groupe, fond, barre, survol, clic droit) et le
  choix de la disposition. Elle garde son fond de survol tant que le pointeur est sur elle ou
  sur sa barre d'actions. Un aperçu et un résultat de recherche n'ont pas de marge de début de
  groupe : sur le web la carte d'un résultat ne garde que ses 6 px de marge.
- `flash.rs` : le réglage `Message::flash` (ici pour tenir la limite de fonctions) et la surbrillance du message visé par un saut, celle du client web (`flash` et
  `flashOverlay`) : un fond d'accent à 16 % qui monte en 0,2 s, tient jusqu'à 2 s puis
  s'efface en 0,6 s, et par-dessus un second fond avec la barre `--text-brand` de 2 px qui
  clignote deux fois dans les 0,6 premières secondes. L'animation s'arrête d'elle-même.
- `bar/` : la barre d'actions au survol et le suivi du pointeur qui la montre.
