# layout

La mise en page de l'éditeur d'un rôle, relevée sur le client web.

## Qui fait quoi

- `page.rs` : `role_editor`, la colonne des rôles à gauche puis l'éditeur (442 px, à 24 px du filet) ; sous les onglets Affichage et Permissions, en-tête et contenu défilent ensemble dans un défileur pleine largeur (sa barre au bord de la fenêtre, comme le web), sous l'onglet Membres la liste virtuelle défile seule sous l'en-tête.
- `side.rs` : `roles_side`, la colonne de gauche (232 px, filet vertical à droite) : « ← Retour », « + » qui crée un rôle, puis les rôles dans leur ordre et @everyone, chacun en ligne de 34 px avec sa pastille de couleur de 12 px ; le rôle ouvert est surligné du gris `pressed_wash` (rgba(151,151,159,0.2) sur le web, non teinté par le thème client).
- `head.rs` : `editor_head`, le titre « Modifier le rôle — nom » et le bouton « … » (le même menu que dans la liste), l'avis de verrou, puis les onglets en 14 px semi-gras sur un interligne de 14 px (mesuré), l'onglet ouvert à l'encre de marque (`--text-brand`), souligné de 2 px, sur un filet de 2 px.

## Comment

La page Rôles passe en mise en page nue du `Sheet` (`roles_bare`) dès qu'un rôle est ouvert : l'éditeur pose lui-même sa colonne, du bord de la navigation au haut de la fenêtre. L'onglet « Liens » du web manque : le cœur n'a pas les liens d'un rôle (rôles liés aux connexions).
