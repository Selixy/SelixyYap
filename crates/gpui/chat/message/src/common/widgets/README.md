# widgets

## Qui fait quoi

- `boxes.rs` : lignes, colonnes, panneaux, identifiant d'un auteur.
- `picture.rs` : images de `ChatContext::pictures`, aperçus des pièces jointes, émojis.
- `press.rs` : éléments cliquables qui émettent un `ChatEvent` (inertes en `Surface::Preview`), clic et
  cache de spoiler d'une pièce jointe.
- `measure.rs` : `measure`, une sonde qui relève la place d'un élément à chaque dessin, et `picker_corner`, le point où poser le sélecteur d'emoji à 8 px à côté d'un bouton, bords hauts alignés (à droite du bouton « Ajouter une réaction » des pastilles, à gauche de celui de la barre du message), comme le client web.

`underlined_on_hover` (`press.rs`) dessine le soulignement des boutons texte (`textButton` du
web) par un filet montré au survol du groupe : un `hover(underline)` de GPUI ne soulignait rien,
le texte étant mis en forme sans l'état de survol (vu à l'écran).
