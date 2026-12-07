# board

L'onglet « Tableau » de la fenêtre de profil : une boîte par widget de jeux.

## Qui fait quoi

- `mod.rs` : `board`, les boîtes et leur titre.
- `covers.rs` : le jeu favori (jaquette, nom, étiquettes) et la grille de jaquettes.
- `tag.rs` : les étiquettes d'un jeu, dans les mots du client web.
- `title.rs` : `widget_title`, aussi utilisé par l'éditeur de profil.

## Comment

- Mesures relevées sur le web : jaquette 88×117, écart 16, boîte à coins de 16 px.
- Une image qui n'est pas au format 3:4 est étirée dans la case, comme sur le web (`object-fit: fill`).
- La grille montre huit jeux, puis « Afficher plus » déplie le reste.
- Les widgets sans jeu (application, personnel, extraits) ne sont pas dessinés ; le menu « ⋯ » d'une boîte
  non plus.
- Chaque étiquette porte l'icône que la table du client web donne à son genre : rosette (niveau), pouce levé
  ou baissé (avis), personne (envie de jouer). Pastille : 6 px à gauche, 8 à droite, icône de 12, écart de 4.
