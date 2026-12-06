# format_bar

`FormatBar` : la barre d'outils posée au-dessus d'une sélection de texte, celle du client web de Discord (mise en forme du texte). Elle prend le point au-dessus de la sélection (`top_center` : le milieu de la sélection, son bord haut) et se centre dessus, la pointe à 4 px de la sélection. Elle se dessine par un `Popout`, avec les couleurs du thème sans le fond dégradé.

## Qui fait quoi

- `builder.rs` : les entrées (`tool` : une icône, allumée ou non, et ce qu'elle fait ; `divider` : un séparateur).
- `view.rs` : la barre (fond, ombre, bouton de 32 px, survol, bouton allumé) et sa position.
- `arrow.rs` : la pointe en triangle sous la barre, partagée dans le kit (la flèche de `HoverTip` aussi).

## Pourquoi

Le client de Discord n'ajoute aucune info-bulle à ces boutons (seulement un nom pour l'accessibilité), la barre n'en a donc pas.
