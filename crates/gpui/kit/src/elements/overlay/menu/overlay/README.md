# overlay

`MenuOverlay` : le bloc d'entrées posé dans une fiche de profil, comme `menuOverlay` de Discord (la carte du compte). Ses entrées sont des `MenuItem` dessinées à ses mesures : 32 px de haut, rayon de 8 px, icône de 16 px, texte atténué qui s'éclaire au survol. Un trait les sépare, inséré de 4 px.

## Qui fait quoi

- `builder.rs` : le bloc et ses entrées.
- `view.rs` : le dessin.
