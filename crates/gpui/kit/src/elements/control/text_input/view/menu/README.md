# menu

Le menu du clic droit d'un champ de saisie, tel que l'application de bureau de Discord le propose (le client web n'a que le menu du navigateur).

## Qui fait quoi

- `open.rs` : l'ouverture au clic droit, la fermeture (Échap, clic au-dehors) et la surface flottante.
- `items.rs` : l'assemblage : les groupes de l'appelant puis ceux du presse-papiers, un séparateur entre deux groupes non vides.
- `entries.rs` : une `TextMenuEntry` de l'appelant (case, lien, sous-menu) en `MenuItem`.
- `clipboard.rs` : couper et copier (seulement sous une sélection), coller (l'action de collage passe par la fenêtre, pour que la saisie de fichiers la voie d'abord) et coller en tant que texte simple (seulement quand le presse-papiers porte du texte et autre chose), avec leurs raccourcis.

## Pourquoi

Le menu n'existe que si l'appelant a donné ses libellés (`TextInput::context_menu`). Les corrections et « Ajouter au dictionnaire » sont réservés au futur plugin.
