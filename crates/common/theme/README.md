# selixyyap-theme

Les couleurs de la fenêtre, en données.

- `theme` : les couleurs de la fenêtre en données : un jeu complet, les thèmes livrés avec SelixyYap, et ceux de la personne tels que `layout.json` les garde, et `DEFAULT`, le thème montré sans choix. Voir docs/themes.md.
- `standard_theme` : les quatre thèmes standard de Discord (Ash, Dark, Onyx, Light), tels que ses réglages les proposent. Voir docs/themes.md.
- `backdrop` : ce que Discord fait de son thème client (mélanges, opacités), pour la fenêtre.
- `gradient` : le dégradé que le thème client d'un compte Discord peint sous les fonds de la fenêtre, un des préréglages de Discord ou celui de la personne. Voir docs/themes.md.

## Utilisation

`selixyyap-core` réexporte chaque module (`pub use selixyyap_theme::theme;`, et de même pour les deux autres). La feature `discord` de cette crate active `selixyyap-discord` et les parties de `standard_theme` et `gradient` qui en dépendent ; `selixyyap-core` l'active avec sa propre feature `discord`.
