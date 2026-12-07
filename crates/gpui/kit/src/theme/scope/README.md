# scope

Un thème posé sur une zone, à la place du thème choisi.

## Qui fait quoi

- `guard.rs` : `standard_light` et `standard_dark` (les thèmes clair et sombre de Discord) et
  `scoped_theme` : `theme` rend le thème donné tant que la garde `ThemeScope` vit (la fiche d'un
  profil clair).
- `value.rs` : `themed(thème, contenu)`, qui construit l'élément `Themed`.
- `element.rs` : le dessin de `Themed`, qui pose le thème pendant que son contenu se construit.
- `tests.rs` : un composant rendu plus tard voit encore le thème.

## Pourquoi

La garde ne vaut que pour ce qui se construit pendant qu'elle vit. Un composant (`RenderOnce`,
tel `Menu`) se construit après, à la mise en page : `themed` couvre ce moment. Le menu « Plus » de
la visionneuse en a besoin (`theme-midnight` sur le web).
