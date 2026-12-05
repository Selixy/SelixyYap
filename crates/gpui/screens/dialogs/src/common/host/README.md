# host

Le support commun des boîtes de dialogue.

- `dialog.rs` : `Dialog`, ce qu'une boîte de dialogue dit d'elle (quand elle s'ouvre, son champ,
  ses réponses, son dessin), et `Answer`.
- `frame.rs` : `Host`, qui suit la session, ouvre et ferme la boîte.
- `focus.rs` : le clavier, pris à l'ouverture et rendu à la fermeture.
- `run/` : ce que `Host` fait des réponses, des touches et du dessin.
