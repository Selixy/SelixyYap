# preview

L'aperçu d'une conversation : `ChatPreview`, la boîte que la page Accessibilité des réglages
montre pour voir l'effet d'un choix d'affichage.

## Qui fait quoi

- `mod.rs` : déclare les fichiers et réexporte `ChatPreview` et `reaction_inks`.
- `view.rs` : `ChatPreview`, ses champs et son rendu, qui pose les éléments dans la boîte (200 px de
  haut, bord de 1 px en `muted` à 20 % (`PREVIEW_EDGE_ALPHA`), fond du panneau des réglages).
- `parts.rs` : l'en-tête d'un message (nom et heure), la place de l'avatar, le texte, le texte avec
  lien et le bouton.
- `reactions.rs` : les deux pastilles de réaction (la première est « à moi », bord et fond
  accentués) et `reaction_inks`, le fond, le bord et la couleur du compte d'une réaction, que les
  réactions des messages utilisent aussi.
- `avatars.rs` : la place de la pile de trois avatars à droite.

## Comment

L'appelant fournit des textes déjà traduits (`SharedString`) et les éléments qui dépendent de la
session : noms (avec le style de nom), avatars (avec décoration et statut). Les émojis sont des
caractères, dessinés par `Twemoji`. Les mesures de la boîte (positions des messages, du bouton et
des avatars) sont des constantes nommées en tête de chaque fichier, relevées sur le client web.
