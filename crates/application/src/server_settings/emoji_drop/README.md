# emoji_drop

Les fichiers glissés sur la page Émoji, comme sur le web : chacun est lu puis envoyé sans passer par
l'éditeur, nommé d'après le fichier.

- `queue.rs` : la file. `advance_emoji_drop` suit chaque événement : il envoie le fichier lu, ou lit
  le suivant. Un envoi refusé rouvre l'éditeur avec son erreur ; la file reprend quand il se ferme.
