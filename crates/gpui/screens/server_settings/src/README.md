# src

Les réglages d'un serveur et d'un salon, dans la fenêtre GPUI.

## Qui fait quoi

- `lib.rs` : déclare `common`, `pages` et `root`, et exporte `ServerSettings`.
- `root/` : l'entité `ServerSettings`, son rendu, son état local et le suivi de la session.
- `pages/` : les écrans et les champs des réglages du serveur et d'un salon.
- `common/` : le cadre et les contrôles, réexportés de `selixyyap-gpui-screens-common`, plus les champs, la confirmation, la barre des changements et les images.
