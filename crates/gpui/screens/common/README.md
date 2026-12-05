# screens-common

`selixyyap-gpui-screens-common` : le cadre et les contrôles que partagent les écrans de réglages (`settings/` et `server_settings/`).

## Qui fait quoi

- `src/` : le code, rangé par responsabilité.

## Comment

- Chaque écran réexporte ce crate dans son `src/common/` par `pub use` ; ses pages importent toujours `crate::common::…`.
- `Ui<S>` et `Handle<S>` sont génériques sur l'écran `S`. Chaque écran en donne un alias (`Ui<'a>`, `Handle`).
- `MenuHost` est le trait que l'écran implémente pour ouvrir et fermer la liste déroulante.
