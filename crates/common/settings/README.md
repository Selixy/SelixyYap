# selixyyap-settings

Ce que changer un réglage fait, pour la fenêtre GPUI : la valeur gardée dans
`layout.json`, son application au cœur et au client, et ce que la fenêtre doit encore redessiner.

## Qui fait quoi

- `src/desk/` : `Desk`, la table sur laquelle un réglage se change, et `Effect`.
- `src/pref/` : les réglages `Pref` et les règles de confidentialité.
- `src/keys/` : le nom et le code d'une touche enregistrée pour un raccourci.
- `src/look/` : les thèmes, leur éditeur et les cosmétiques des profils.
- `src/voice/` : les réglages vocaux.

## Utilisation

- `Desk::new(client, layout, writes)` ; `writes` à `false` applique sans écrire (aperçu).
- `Desk::pref` rend le réglage quand la fenêtre doit le traiter elle-même.
- La fenêtre lit ensuite `Desk::effects`.
