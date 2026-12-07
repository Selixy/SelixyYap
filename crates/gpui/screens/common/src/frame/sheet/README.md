# sheet

## Qui fait quoi

- `sheet.rs` : `Sheet`, la couche plein écran des réglages d'un serveur (navigation à gauche, page de largeur réglable, rond de fermeture « ESC » à droite de la page) avec, au choix, une barre du bas (`view_with_bar`) ; `view_filled` remplit la hauteur sans défilement global, la page gère ses propres défilements. `view_bare` fait de même sans marges : la page part du bord de la navigation et du haut de la fenêtre (l'éditeur d'un rôle du web, qui pose sa propre colonne). Sinon la zone de défilement s'étend jusqu'au bord droit de la fenêtre, comme sur le web, pour que sa barre ne chevauche pas la page ; le rond « ESC » est posé par-dessus, hors défilement. Le fond de la page est `panel` (`--background-base-low` du client web, mesuré sur ses réglages), celui de la navigation `sidebar` (`--background-base-lowest`).
- `parts.rs` : la navigation de gauche (`side`), la colonne de la page (`column`), le rond « ESC » (`escape`) et la barre du bas (`bottom_bar`).
- `page.rs` : `page`, la page selon la mise en page : défilante, remplie (largeur fixe) ou nue (du bord de la navigation jusqu'au bord droit de la fenêtre, pour qu'une barre de défilement y tombe comme sur le web).
