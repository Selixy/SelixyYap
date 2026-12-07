# ui

Ce qu'une page lit pour se dessiner et les actions qu'elle envoie.

## Qui fait quoi

- `context.rs` : `Ui<S>`, l'écran, le cœur, le contexte de chat et le contexte de rendu.
- `handle.rs` : `Handle<S>`, qui fait d'un clic une action du cœur (`send`) ou un changement de l'écran (`act`).
- `layout_handle.rs` : `modify` et `store` de `Handle<S>`, qui changent la disposition enregistrée.
- `mesures.rs` : les dimensions des pages.

`DESCRIPTION_MAX_WIDTH` : Discord borne la note à 70ch (573 px). GPUI mesure les lignes sans
crénage : à 573 px certaines notes coupaient un mot plus tôt que le web, à 580 px d'autres coupent un
mot plus tard (Permissions de messagerie). Aucune largeur unique ne donne toutes les coupures.
