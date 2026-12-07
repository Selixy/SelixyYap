# chrome

Ce qui entoure une image ou une vidéo, aux mesures de la grille du client web
(`carouselModal`, marges 36 et 24).

## Qui fait quoi

- `top.rs` : l'auteur et l'heure (`topBar`, `author`), la croix (`button_zpnerZ`) et le fond
  commun des boutons.
- `actions.rs` : la barre `actionButtons` : zoomer, transférer, enregistrer (vidéo seule),
  ouvrir dans le navigateur et « Plus ».
- `gallery.rs` : les flèches (`nav`) et les vignettes (`galleryItem`) d'un message à plusieurs
  médias.
- `extra/` : le menu « Plus » et la barre des fichiers et messages vocaux.

## Pourquoi

- Zoomée, l'image ne garde que la croix, comme sur le web.
- Transférer ferme la visionneuse avant d'ouvrir la fenêtre de transfert, qui serait sinon
  cachée dessous.

`actions.rs` encadre chaque bouton de la barre pour son survol (`framed`). Le bouton « Plus »
perd son infobulle tant que son menu est ouvert, et le menu s’ouvre à 12 px du bord droit
(`menu_M3qk4j` relevé à y=90) sous le thème de la visionneuse (`themed`).
