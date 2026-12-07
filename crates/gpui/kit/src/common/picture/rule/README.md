# rule

- `play.rs` : `Motion` et `play_of`, qui rend en continu, au survol ou figé.
- `settings.rs` : `Animations`, global posé par la session, et `Stickers`.
- `tests.rs` : la règle, réglage par réglage.

| `Motion` | Endroits | Par défaut | Ce qui l'arrête |
|---|---|---|---|
| `Media` | GIF, bannières, visionneuse, pièces jointes | continu | lecture des GIF coupée ou animations réduites : survol |
| `Emoji` | émojis | continu | émojis animés coupés ou animations réduites : figé |
| `Sticker` | autocollants des messages | continu | « à l'interaction » ou réduites : survol ; « jamais » : figé |
| `StickerChoice` | sélecteur d'autocollants | survol | « jamais » : figé |
| `Card` | avatar, décoration et cadre d'une carte de profil | continu | réduites : survol |
| `Listed` | avatars des listes, icônes de serveur | survol | réduites : survol |

Les règles viennent du client web : sa bannière joue fenêtre au premier plan si la lecture des GIF
est permise, sinon au survol ; la réduction des animations coupe la lecture des GIF et des émojis et
met les autocollants « à l'interaction » ; ses listes et son rail ne chargent que des images fixes
tant que le pointeur n'est pas dessus.
