# sheet

`Sheet`, la modale du kit dont le corps garde le même écart entre ses parties.

- `head.rs` : la boîte (480 px de large), son titre, son sous-titre, sa taille et son pied.
- `look.rs` : son centrage, sa barre d'actions (`action_bar`), sa disposition en palette et son habillage.
- `body.rs` : les parties du corps, la `Modal` obtenue et les surfaces posées à côté d'elle (`overlay` : un menu ouvert depuis la modale, dessiné au-dessus d'elle et hors d'elle, car GPUI refuse un différé dans un différé).
