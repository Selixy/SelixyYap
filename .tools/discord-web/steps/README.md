# steps

- `run.js` : `run(nom, ...étapes)` s'assure que le navigateur tourne, ouvre l'onglet du nom,
  remet la page à la taille des réglages et joue chaque étape (`verbe reste`) ; un verbe
  inconnu ou une étape en erreur arrête la suite.
- `verbs/` : les verbes.
- `index.js` : réexporte `run`.
