# resize

## Qui fait quoi

- `width.rs` : `Width`, la largeur de la barre latérale (rail compris), partagée par un global : la barre, le panneau du compte et la poignée la suivent. Bornée entre 264 et 432 px (défaut 375), comme Discord ; relue de `sidebar_width` dans `layout.json` au démarrage et écrite au relâchement, seulement si elle a changé.
- `handle.rs` : `SidebarHandle`, la poignée invisible de 4 px sur le bord droit de la barre. Au survol et pendant le glissement elle prend le gris « fort » de Discord, le curseur est celui du redimensionnement horizontal. Pendant le glissement une couche transparente couvre la fenêtre pour garder ce curseur.

## Comment

Le glissement mesure le déplacement de la souris depuis l'appui ; seules les vues qui dépendent de la largeur se redessinent, et rien ne se redessine quand la largeur borne.

## Pourquoi

Le client web de Discord redimensionne ainsi sa barre latérale (poignée `sidebarResizeHandle`, 264 à 432 px, largeur gardée).
