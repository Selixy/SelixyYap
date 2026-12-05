# model

Ce qu'un pseudo dessine.

## Qui fait quoi

- `name.rs` : `Name`, sa couleur de rôle, son style, sa personne et sa taille. Dans un serveur, la couleur de rôle prime sur les couleurs du style (`NameStyle::under_role`) : il ne reste du style que sa police et son animation, dessinées dans la couleur du rôle.
- `options.rs` : `base` (la couleur de repli quand il n'y a pas de couleur de rôle), `effect` (la couleur, le dégradé et l'effet du style ne se dessinent que sur demande : dans le profil, la carte du profil et le panneau de compte ; partout ailleurs seule la police du style compte) et la graisse.
- `layout.rs` : `inherit` (sans style actif, le pseudo prend la couleur du texte parent : ligne de liste atténuée au repos) et `line` (la hauteur de ligne).
- `options.rs` aussi : `hovered` (le survol d'une zone que l'hôte suit), `hover_group` (le groupe de l'hôte, lu par `Name`) et `looped` (animation en boucle tant que survolé).
