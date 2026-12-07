# curve

Les courbes d'animation reprises du client web.

- `bezier.rs` : `cubic_bezier`, une courbe CSS `cubic-bezier(x1, y1, x2, y2)` à un instant donné.
- `ease.rs` : `ease_in_out_web`, `Easing.inOut(Easing.ease)` du client web (module 703806 :
  `ease` est `bezier(.42, 0, 1, 1)`, `inOut` la reflète autour du milieu). L'`ease_in_out` de
  GPUI est une autre courbe, quadratique.
