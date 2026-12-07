# settings

- `settings.js` : lit `.env/paths.env` à la racine du dépôt et expose les réglages en
  constantes ; les clés sont décrites dans le README de `discord-web`.
- `index.js` : réexporte les constantes.

Une valeur déjà présente dans l'environnement l'emporte sur celle du fichier.
