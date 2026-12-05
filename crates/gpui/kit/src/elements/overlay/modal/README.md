# modal

`Modal` : la fenêtre assombrie et une carte au centre, avec en-tête (titre de 20 px, sous-titre, croix de 40 px posée dans le coin), corps qui défile (les enfants) et pied sans fond (`footer`, un appel par bouton). Marges de 24 px. `centered` centre l'en-tête (titre de 24 px) comme les boîtes d'ajout de serveur ; `action_bar` reprend la modale à barre d'actions de Discord (« Gérer les comptes ») : le sous-titre prend toute la largeur, seule la ligne du titre laisse la place de la croix, et 24 px séparent le corps du pied au lieu de 48, la croix fait 20 px ; `palette` pose une carte de 680 px en haut de la fenêtre, sans en-tête ni croix, comme le sélecteur rapide. Tailles `ModalSize` des classes de Discord (`Form` : 480 px). Un clic sur le fond ou la croix appelle `on_dismiss`. Elle se pose en dernier enfant de la racine de la fenêtre ; elle n'est pas différée, pour qu'un `Popout` ouvert depuis elle passe au-dessus.

## Qui fait quoi

- `builder.rs` : la modale et ses réglages.
- `look/` : `ModalSize` et sa largeur (`size.rs`), les options `palette`, `centered`, `action_bar` et `decorate` (`options.rs`).
- `parts.rs` : l'en-tête et le pied.
- `view.rs` : le fond, la carte et le dessin.
