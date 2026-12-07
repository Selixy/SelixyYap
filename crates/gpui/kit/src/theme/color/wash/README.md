# wash

## Qui fait quoi

- `states.rs` : les couleurs d état : parole, sélection, danger, résultat trouvé.
- `grounds.rs` : les fonds mêlés au thème : bordure, entrée active, spoiler (`--spoiler-hidden-background` et son survol).
- `controls.rs` : le fond d'un champ (`--input-background-default`, noir à 12 %) et les couleurs du bouton radio (`.outerRadioBase_oJuRbG` : anneau de 1 px, gris à 64 % au repos et 12 % choisi, fond noir à 8 %), et le bleu de l'icône d'un bandeau d'information (`--icon-feedback-info`), et le bord de l'interrupteur (`.switchIndicator_9AraPt`).

`icon_hover_colors` (`grounds.rs`) : le fond et la bordure d’un bouton à icône survolé
(`icon-only_F7qvhY:hover` : le voile gris à 20 % et à 16 %).
- `marks/` : le code en ligne, les mentions et le voile des vignettes.
