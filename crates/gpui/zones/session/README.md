# selixyyap-gpui-session

Le client, partagé par les zones de la fenêtre GPUI.

## Qui fait quoi

- `src/session/` : `Session`.
- `src/preferences/` : les préférences de la personne.

## Contrat

`flush_all` écrit sur le champ ce que `layout.json` attend encore ; le programme l'appelle en
quittant.
