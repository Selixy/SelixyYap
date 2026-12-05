# src

Les réglages de la personne, dans la fenêtre GPUI.

## Qui fait quoi

- `lib.rs` : déclare `common`, `frame`, `pages` et `root`, et exporte `Settings`.
- `root/` : l'entité `Settings`, son rendu, ses actions d'écran et le suivi de la session.
- `frame/` : la colonne de navigation (compte, recherche, sections et sous-sections).
- `pages/` : une page par section des réglages.
- `common/` : le cadre et les contrôles, réexportés de `selixyyap-gpui-screens-common`, plus le curseur.
