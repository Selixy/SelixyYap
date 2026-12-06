# notice

`Notice`, le bandeau d'avis du haut de la fenêtre (classe `notice` du client web) : 37 px avec son trait du haut
(ligne de 36 px), le coin haut gauche arrondi à 8 px, le trait du cadre (`--app-frame-border`) en haut et à
gauche, le message centré en 14 px moyen, le bouton d'action à 10 px du texte (24 px de haut, trait de 1 px
de la couleur du texte, coins de 3 px, 10 px de marge interne, voile au survol) et la croix de fermeture
dans un carré de 36 px collé à droite.

## Qui fait quoi

- `view.rs` : `Notice::new(id, tone, message)`, `action(label, clic)`, `on_close(clic)`.
- `metrics.rs` : les mesures de la classe `notice` (hauteur, marges, bouton, croix).

- `shown.rs` : `set_notice_shown` et `notice_shown`, l'état « un bandeau est affiché » ; la barre latérale y perd son coin haut gauche arrondi (carré sous le bandeau, comme Discord).

Le bouton du ton avertissement prend `--status-warning-text` (noir sur les thèmes sombres) par `notice_button_color`. Les couleurs viennent de `notice_colors` (`theme/color/notice.rs`), selon le ton `NoticeTone`.
