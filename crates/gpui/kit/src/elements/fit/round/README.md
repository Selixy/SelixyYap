# round

`RoundText`, une ligne de texte simple dont la largeur est arrondie au pixel le plus proche, là
où le texte de GPUI l'arrondit au pixel supérieur. Le client web arrondit ainsi la largeur d'un
menu calé sur son contenu : le `Menu` s'en sert pour ses libellés.

## Qui fait quoi

- `text.rs` : la structure `RoundText`, son constructeur, `strong` (les parties en gras et leur
  style) et `shaped`, qui met la ligne en forme avec le style de texte donné.
- `element.rs` : l'`Element` de GPUI. La mise en page met la ligne en forme, demande sa largeur
  arrondie sur la hauteur de ligne, et garde la ligne et la hauteur ; le dessin peint cette même
  ligne à l'origine des bornes.

## Piège

Le style de texte de la fenêtre n'est pas le même au dessin qu'à la mise en page : la taille de
texte de la rangée du menu (14 px) n'y est plus. Remettre la ligne en forme au dessin la peignait
plus grande que la place calculée, et les libellés longs étaient coupés. La ligne est donc mise
en forme une seule fois, à la mise en page.

La couleur fait exception : le survol d'une rangée la change au dessin seulement. Le style de la
mise en page est donc gardé, et la ligne remise en forme avec la seule couleur courante quand
elle diffère, pour qu'un libellé atténué s'éclaire au survol (carte du compte).
