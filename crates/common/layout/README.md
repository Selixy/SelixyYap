# selixyyap-layout

`layout.json`, le fichier du dossier de données où la fenêtre garde son arrangement et ses réglages, lu par la fenêtre GPUI.

## Qui fait quoi

- `src/kept/` : ce que garde le fichier : `Layout`, `Prefs`, `Voice`.
- `src/file/` : sa lecture et son écriture.
- `src/apply/` : ce qui en est transmis au cœur, aux textes, à l'horloge et au thème.

## Utilisation

- Lire : `Layout::read(dossier)`. Un fichier absent ou illisible ne garde rien ; une clé illisible ne perd qu'elle-même.
- `Layout::open` et `store` écrivent dans le dossier ; une fenêtre en lecture seule n'appelle que `read`.
- La feature `test-fixtures` ouvre `hold_volumes` aux tests des fenêtres.
- Les fichiers des personnes portent déjà ces clés : une clé garde son nom et son sens.
