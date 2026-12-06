# fade

Un masque alpha vertical posé sur un sous-arbre : son contenu devient transparent vers le bas,
on voit à travers ce qui est dessous (le fond du salon, thème en dégradé compris).

## Qui fait quoi

- `faded.rs` : `faded(enfant, fondu)`, l'élément `Faded` et `BottomFade` (`height` : la bande
  du bas où le contenu s'efface ; `clear` : sa partie basse, entièrement transparente).
- `element.rs` : l'élément GPUI, qui peint l'enfant sous un `ContentMask` portant un
  `ContentFade` (opaque en haut de la bande, transparent à `clear` du bas).

## Comment

Le masque passe par le `ContentMask` de GPUI, que les shaders appliquent à chaque primitive
(`vendor/gpui/README.selixyyap.md`, « Fondu des masques de contenu ») : rien n'est repeint
par-dessus. Sans fondu (`None`), l'enfant est peint tel quel et rien ne coûte.
