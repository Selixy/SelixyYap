# body

## Qui fait quoi

- `content.rs` : le texte (`RichText`), « (modifié) », l'attente d'une application. Sans texte, « (modifié) » (`edited_alone`) passe sous les pièces jointes, embeds et composants, comme sur le web (ligne de 20 px après `.container_YUQhib`).
- `status.rs` : envoi en cours, en attente ou échoué ; message visible de soi seul.
- `upload.rs` : la carte d'envoi des fichiers comme Discord (nom ou nombre de fichiers, taille,
  barre de progression, croix « Annuler l'upload »).
- `stack.rs` : l'ordre du contenu et des accessoires.

« (modifié) » seul sous les embeds prend au-dessus de lui les 4 px d'écart (`gap`) de
`.container_YUQhib`, entiers : la pile du message n'ajoute rien entre l'embed et la mention.
