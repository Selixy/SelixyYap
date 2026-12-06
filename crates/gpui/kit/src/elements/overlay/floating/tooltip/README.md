# tooltip

`Tooltip` : l'info-bulle, avec un texte (`Tooltip::text`) ou un contenu construit (`Tooltip::build`).

## Qui fait quoi

- `view.rs` : la vue.
- `side.rs` : `side_tip`, l'info-bulle posée à droite d'un élément et centrée sur lui. À l'appelant de ne la dessiner que pendant le survol.
- `above.rs` : `above_tip`, la bulle du contenu posée au-dessus de son élément parent, centrée sur lui, à 8 px (comme le web). Elle se dessine en différé, donc hors du rognage des listes et des panneaux. Le parent doit être `relative()`, et l'appelant ne la dessine que pendant le survol. Elle reprend le style des infobulles riches du client web (fond, marge, rayon, anneau et ombre, texte 14 px) : `rich_bubble` donne cette bulle seule, à garnir (survol, clic), et `place_above` pose n'importe quelle bulle au-dessus du parent, à l'écart voulu.
- `hover.rs` : `HoverTip`, un élément qui montre une infobulle de texte au-dessus de lui dès que le pointeur y entre et la retire dès qu'il en sort, sans le délai de `Tooltip` : celle des petits boutons du client web (« Ajouter une réaction » à côté des pastilles), avec sa flèche vers le bas. Il garde son survol dans un état lié à son identifiant.

## Comment ça s'utilise

```rust
div().id("pin").tooltip(Tooltip::text(label))
```
