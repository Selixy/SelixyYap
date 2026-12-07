# overlay

Les surfaces posées au-dessus de la fenêtre.

## Qui fait quoi

- `menu/` : `MessageMenu`, le menu d'un message.
- `dialog/` : la confirmation avant de supprimer un message et l'alerte d'un vote refusé.
- `picker/` : `Picker`, le sélecteur d'emojis, de GIF et d'autocollants.
- `common/` : ce que les deux partagent.

## Comment

Chacune est une vue qui prend le clavier quand elle s'ouvre et le rend à sa fermeture.
