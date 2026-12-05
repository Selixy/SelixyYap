# pictures

Les images des messages, converties pour GPUI.

## Qui fait quoi

- `store/` : `Pictures`, les images prêtes et celles qui manquent (`pictures.rs`), et leur libération (`release.rs`) : `let_go_core` retire celles que le cœur ne garde plus, `let_go_previews` les aperçus de messages qui n'ont pas été dessinés depuis la dernière libération ; chacune libère aussi la texture de la fenêtre.
- `render.rs` : la conversion d'une image du cœur (RGBA) vers GPUI (BGRA).
- `moving/` : l'élément qui dessine une image, animée ou non (`draw.rs`, `schedule.rs`, `build.rs`). `moving` (horloge commune, sans fin) et `moving_with` (`Playback` : l'instant où l'image repart et le nombre de lectures de l'APNG, après quoi elle tient sa dernière image et plus aucun minuteur n'est armé) tournent toujours ; `hovering` ne tourne que sous la souris ; `held` garde la première image. L'image du moment se calcule sur une horloge commune ; la fenêtre n'est réveillée qu'à l'échéance de l'image suivante, seulement si l'élément est visible et si la fenêtre a le focus (sans focus l'image se fige, la prise de focus redessine). Le minuteur disparaît avec l'élément.
- `cadence/` : `frame_at` et `played_at` (qui tient la dernière image après la dernière lecture), l'image à montrer et l'attente avant la suivante, d'après les délais (un délai de 10 ms ou moins vaut 100 ms, comme dans un navigateur).
- `Pictures::plays` : le nombre de lectures déclaré par le fichier (0 : sans fin).
- `Pictures::get_moving` : la version animée d'une adresse si elle existe, sinon l'adresse elle-même.
