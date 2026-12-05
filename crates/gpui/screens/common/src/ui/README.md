# ui

Ce qu'une page lit pour se dessiner et les actions qu'elle envoie.

## Qui fait quoi

- `context.rs` : `Ui<S>`, l'écran, le cœur, le contexte de chat et le contexte de rendu.
- `handle.rs` : `Handle<S>`, qui fait d'un clic une action du cœur (`send`) ou un changement de l'écran (`act`).
- `layout_handle.rs` : `modify` et `store` de `Handle<S>`, qui changent la disposition enregistrée.
- `mesures.rs` : les dimensions des pages.
