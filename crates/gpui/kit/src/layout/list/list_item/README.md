# list_item

`ListItem` : avant (`leading`), libellé, sous-libellé, après (`trailing`). États : sélectionné, survolé, non lu (pastille au bord et texte appuyé), atténué (`muted`). `hover_trailing` : des boutons montrés au survol ou sur la ligne sélectionnée. Clic (`on_click`), clic droit (`on_context_menu`) et `on_dwell` : appelé quand le pointeur est resté sur la ligne (`dwell`, `HOVER_DWELL`).

Le libellé tient sur 20 px de ligne et le sous-libellé (12 px sur 16) le chevauche de `LIST_SUBLABEL_OVERLAP`. Le sous-libellé hérite de la couleur de la ligne : atténuée au repos, `strong_text` au survol (suivi par un état, car un texte déjà mis en forme ne lit pas le style de survol), appuyée sur la ligne sélectionnée ou non lue. La couleur et la graisse sont posées après le style de l'appelant, qui les écraserait sinon. `inks` (`ListInks` : repos, survol, choisie ou non lue) remplace les trois encres par défaut (`muted`, `strong_text`, `text`) : les salons y passent les encres de Discord.

## Qui fait quoi

- `builder.rs` : la ligne et son contenu.
- `states.rs` : les états et les évènements.
- `inks.rs` : `ListInks` et `inks`.
- `view.rs` : le dessin.
