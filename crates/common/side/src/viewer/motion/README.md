# motion

Le mouvement de la visionneuse, repris du code du client web (`MediaViewerModal`).

## Qui fait quoi

- `spring.rs` : `Spring`, le ressort du client web (tension 300, friction 30, masse 1), calculé
  à l'instant demandé et posé sur sa cible dès qu'il ne bouge plus.
- `fade.rs` : `Fade`, le fondu de 150 ms en `ease-out` de ses boutons (`base_MMA_-K`).
- `pan.rs` : le zoom unique à 2,5, les bornes du déplacement, le point gardé sous le curseur au
  clic et les 20 pixels qui séparent un clic d'un glissement.
- `tests.rs` : ces valeurs.

## Pourquoi

Le temps est donné par l'appelant : rien ne tourne tout seul, et la fenêtre ne redemande une
image que tant qu'un mouvement n'est pas posé. Il n'y a pas d'inertie, comme sur le web.
