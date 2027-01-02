# display

Les éléments qui montrent un état.

## Qui fait quoi

- `badge.rs` : `Badge`, la pastille numérique ; le libellé vient de l'appelant, vide elle ne montre rien, `ring` l'entoure de la couleur du fond.
- `keycap.rs` : `keycap`, une touche de clavier (bordure, fond léger, rayon et marges du client web) ; le contenu, texte ou icône, vient de l'appelant.
- `drawn/` : `Qr`, un code QR, et `Separator`, un trait horizontal ou vertical ; `subtle` lui donne le `--border-subtle` du client web, celui des filets de la barre latérale des réglages.
- `preview/` : `ChatPreview`, l'aperçu d'une conversation (deux messages, réactions, un lien, un bouton et trois avatars) dessiné aux mesures du client web, pour les réglages.
- `spinner/` : `Spinner`, l'indicateur de chargement.
