# tooltip

`Tooltip` : l'info-bulle, avec un texte (`Tooltip::text`) ou un contenu construit (`Tooltip::build`).

## Qui fait quoi

- `view.rs` : la vue.
- `side.rs` : `side_tip`, l'info-bulle posée à droite d'un élément et centrée sur lui. À l'appelant de ne la dessiner que pendant le survol.
- `above.rs` : `above_tip`, la bulle du contenu posée au-dessus de son élément parent, centrée sur lui, à 8 px (comme le web). Elle se dessine en différé, donc hors du rognage des listes et des panneaux. Le parent doit être `relative()`, et l'appelant ne la dessine que pendant le survol. Elle reprend le style des infobulles riches du client web (fond, marge, rayon, anneau et ombre, texte 14 px).

## Comment ça s'utilise

```rust
div().id("pin").tooltip(Tooltip::text(label))
```
