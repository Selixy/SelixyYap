# entry

Une entrée du journal d'audit.

## Qui fait quoi

- `row.rs` : `audit_row`, une entrée du journal et, ouverte, ses lignes numérotées.
- `words.rs` : une phrase du journal ; les noms que le cœur met en gras, et les dates, en graisse 500 à l'encre du texte (`strong` du web).

## Mesures

Relevées sur le client web : une entrée fait 70 px (bord de 1 px `--border-subtle`, `border_subtle` du kit ; fond `--background-surface-high`, `raised` du thème), 8 px entre deux entrées. Le titre en 16 px sur un interligne de 20 px, la date dessous en 14 px sur 18 px à l'encre atténuée, au format de `clock::calendar` (« vendredi dernier à 19:07 », puis la date courte).

L'icône de gauche : le web dessine une image par type de cible (membre, invitation, serveur, message, rôle…) avec une pastille de couleur selon l'action, des images de Discord qu'on ne copie pas. On garde un glyphe par action (plus, crayon, poubelle) aux couleurs des pastilles : `live` pour une création, `loud` pour une modification, `danger` pour une suppression.
