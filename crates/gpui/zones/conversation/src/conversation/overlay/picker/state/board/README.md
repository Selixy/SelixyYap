# board

- `build.rs` : `Board` et `Content` ; la grille est refaite quand sa signature change ; les
  tailles et la partie visible. Les tailles du web (498 x 486) comprennent le bord : le contenu
  en retire les 2 px du bord du popout.
- `ask.rs` : les images demandées au cœur pour la partie visible, quand elle change.
