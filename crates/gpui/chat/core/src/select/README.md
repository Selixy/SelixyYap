# select

La sélection de texte d'une liste de messages, générique : elle ne connaît ni les messages ni leur mise en page.

## Qui fait quoi

- `model/` : `BlockKey` (message, place dans le message, partie), `Pos`, `Unit` (la plage choisie par un clic : un point, un mot ou une ligne), `Flow` (ce qu'un bloc de texte doit savoir faire) et l'état.
- `handle/` : `Selection`, la poignée partagée (`Rc`) : enregistrer les blocs dessinés, dire la plage choisie d'un bloc, effacer, composer le texte copié.
- `gesture/` : les écouteurs de la souris et du clavier, et le défilement automatique.

## Comment

Une `Selection` par liste (la liste de la conversation la crée). `wrap` pose autour de la liste deux toiles invisibles : la première vide le registre des blocs avant chaque image et écoute la souris, la seconde, peinte après la liste, fait défiler quand le pointeur dépasse le bord pendant un glissement. Chaque bloc de texte dessiné s'enregistre (`register`) avec sa zone et son `Flow` ; seuls les blocs en vue existent donc dans le registre.

Les extrémités gardent leur `Flow` : la sélection tient par position logique (message, bloc, octet), et les rangées sorties de la vue gardent leur part. Le rang des messages (`set_order`) donne l'ordre entre messages. Le texte copié prend, pour un message entier hors de vue, `set_copy` ; pour les extrémités et les blocs en vue, le `Flow`.

Un double clic prend le mot, un triple clic la ligne (jusqu'au retour à la ligne compris), Maj + clic étend, glisser prolonge par mot ou par ligne si le clic en venait. Échap efface, Ctrl + C copie (et le texte passe dans la sélection primaire au relâchement). Un clic hors de la liste efface.
