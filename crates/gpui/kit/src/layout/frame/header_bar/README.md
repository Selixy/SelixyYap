# header_bar

`HeaderBar` : l'icône (20 px, suivie de 8 px) ou un élément de tête, le titre (graisse 500, `body-md/medium` de Discord), un point, le sous-titre, des éléments libres (les enfants), puis la barre d'outils (`tool`). Son fond est le niveau `Level` donné par `level` (`Lower` par défaut, celui des en-têtes de Discord), peint sous la bordure du bas. `status` remplace le sous-titre par un statut sans point, décalé comme celui d'un message privé.

## Qui fait quoi

- `builder.rs` : la barre et ses parties.
- `title.rs` : le bloc du titre et du sous-titre, tronqués ; `controls` (les onglets d'un en-tête) n'est pas tronqué : la troncature ne descend pas jusqu'à leur texte.
- `view.rs` : la barre d'outils et le dessin.
