# draw

## Qui fait quoi

- `render.rs` : le dessin d'un `Badge` selon son `BadgeKind`.
- `tag.rs` : la puce d'un tag de serveur et celle d'un mot sur la couleur
  d'accent.

La puce sur la couleur d'accent suit `.botTag_feVUtO.rem_feVUtO` : 15 px de haut,
4,4 px de marge intérieure, mot en 12,8 px demi-gras. La coche d'une application
vérifiée suit `.botTagVerified_feVUtO` : 16 px, tirée de 3,2 px vers la gauche. Son tracé plein est celui du web
(`verified-check.svg`), distinct de la coche fine des menus.
