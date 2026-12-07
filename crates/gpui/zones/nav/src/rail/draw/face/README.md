# face

## Qui fait quoi

- `server.rs` : l'image ou les initiales d'un serveur, l'avatar d'un message privé ou d'un groupe
  d'une messagerie avec son logo ; `server_icon` sert aussi hors du rail.
  Une icône animée joue sous le pointeur, comme sur le web (`Motion::Listed`).
- `folder.rs` : un dossier, déplié (icône de 40 px) ou fermé (48 px, avec l'aperçu de ses serveurs).
