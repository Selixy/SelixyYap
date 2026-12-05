# menu

Le menu d'un message, ouvert sur `ChatEvent::Menu` que la `Session` réémet.

## Qui fait quoi

- `state/` : `MessageMenu`, son ouverture, sa fermeture, ce que le cœur permet et ce que fait
  chaque ligne.
- `view/` : le dessin.
- `anchored/` : le menu ancré à une personne ou à une cloche.

## Comment

Un `Popout` à la position du pointeur porte la rangée des réactions puis un `Menu`. Échap, un
clic au-dehors, un choix ou la disparition du message le ferment. Maj et clic sur la ligne de
suppression supprime sans demander.

Les lignes suivent le menu du client Discord : « Ajouter une réaction », « Voir les réactions »
(si le message en a, ouvre la fenêtre `Reactions` des dialogues), les actions du message,
« Copier le texte » (le corps du message au presse-papiers), puis signaler ou supprimer en rouge
et l'identifiant. Absentes faute d'action dans le cœur : « Marquer un message », « Créer un
rappel », « Applications » et « Dicter le message ».
