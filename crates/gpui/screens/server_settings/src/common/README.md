# common

Ce que partagent les pages des réglages d'un serveur et d'un salon.

## Qui fait quoi

- `mod.rs` : réexporte tout `selixyyap-gpui-screens-common` (cadre, navigation, liste déroulante, textes, mises en page, contrôles, mesures).
- `ui/` : les alias `Ui` et `Handle` pour `ServerSettings`, son implémentation de `MenuHost`, `Env` (de quoi reconstruire un `Ui` dans une liste virtuelle), `empty` (l'état vide d'une liste) et `pager`.
- `fields/` : les champs de texte et `entry`, le champ ou sa valeur figée.
- `parts/` : les images, `reveal` (bouton visible au survol), la fenêtre de choix d'image et `text/` (titres, intitulés et `Page`).
- `frame/` : la confirmation, la barre des changements, les boutons des dialogues et le cadre des réglages d'un serveur (`server/`).
