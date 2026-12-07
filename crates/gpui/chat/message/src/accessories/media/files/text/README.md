# text

L'aperçu d'un fichier texte ou code, comme celui du client web.

## Qui fait quoi

- `frame.rs` : le cadre ; `previewed` dit si la pièce jointe en a un ;
  `whole_text` est la fenêtre « Voir le fichier entier » de la visionneuse.
- `body.rs` : la zone de texte : roue d'attente, Markdown rendu ou texte à
  chasse fixe.
- `labels.rs` : taille, libellé du chevron et mention de ce qui reste.
- `footer/` : le pied (`row.rs`) et le menu « Plus » (`more.rs`).

## Comment

L'état de chaque aperçu (déplié, menu, retour à la ligne, source du Markdown)
vit dans les `revealed` de la `Session`, basculé par `ChatEvent::Toggle`.
`ChatEvent::Save` enregistre le fichier.

## Pourquoi

- Le Markdown est découpé aux lignes vides, comme les paragraphes du web, puis
  chaque bloc passe par l'analyse des messages : tableaux, filets et titres de
  niveau 4 à 6 s'affichent tels qu'écrits.
- Pas de choix du langage : la fenêtre n'a pas de coloration syntaxique.
