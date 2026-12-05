# motion

L'animation des styles de pseudo, d'après `[or4Hj]` de Discord (`animated`, `loop`).

## Qui fait quoi

- `track.rs` : l'état d'un pseudo (survol du pseudo, de sa zone, nombre de lectures).
- `watch.rs` : lit le survol du groupe d'un hôte (`Name::hover_group`) à chaque mouvement.
- `keys.rs` : images clés de Discord, avec la courbe cubique de chaque intervalle.
- `curves/` : `timing.rs` (durée et courbes), `color.rs` (couleurs de néon et de toon), `shape.rs` (rebond du pop, défilement du prisme, écrasement du gummy).

## Comment

- Au repos le pseudo est dessiné comme avant, sans image demandée. Le survol (du pseudo, de
  `Name::hovered` ou de `Name::hover_group`) montre l'effet et lance l'animation ; sans survol,
  seul `effect(true)` montre l'effet, immobile.
- Néon (4 s) : scintillement du blanc vers une teinte claire. Toon (4 s) : le balayage
  vertical du dégradé, réduit à une couleur. Pop (4 s) : le texte et son ombre rebondissent.
  Prisme (2 s, linéaire) : les couleurs défilent d'un cycle. Gummy (4 s, 50 ms de décalage par
  lettre) : chaque lettre s'écrase en largeur et en hauteur (`draw/gummy.rs`). Dégradé, lueur
  et uni n'ont pas d'animation.
- Jouée une fois, ou en boucle tant que le pseudo est survolé (`Name::looped`). Aucune image
  n'est demandée après la fin d'une lecture.
- Réglage « Réduire les animations » (`ChatContext::reduced_motion`) : l'effet se montre sans
  bouger. « Animer automatiquement » (`always_moving`) : une lecture à l'affichage. Fenêtre sans
  focus : pas d'animation.
