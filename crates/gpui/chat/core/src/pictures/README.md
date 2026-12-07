# pictures

Les images des messages, converties pour GPUI.

## Qui fait quoi

- `store/` : `Pictures`, les images prêtes et celles qui manquent (`pictures.rs`), et leur libération (`release.rs`) : `let_go_core` retire celles que le cœur ne garde plus, `let_go_previews` les aperçus de messages qui n'ont pas été dessinés depuis la dernière libération ; chacune libère aussi la texture de la fenêtre.
- `render.rs` : la conversion d'une image du cœur (RGBA) vers GPUI (BGRA).
- Le dessin et l'animation sont dans le kit (`kit/src/common/picture/`).
- `Pictures::plays` : le nombre de lectures déclaré par le fichier (0 : sans fin).
- `Pictures::get_moving` : la version animée d'une adresse si elle existe, sinon l'adresse elle-même.
