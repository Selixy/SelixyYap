# link

Les liens Discord écrits dans un message.

## Qui fait quoi

- `route.rs` : `link_ready` et `route_link`, l'action qu'ouvre un lien (salon, message, serveur, invitation…).
- `label.rs` : `PlaceNames`, ce qu'un lien vers un salon ou un message affiche à la place de son adresse.
- `tests.rs` : ce qu'affichent les liens selon le serveur ouvert et les salons connus.

## Comment

`PlaceNames::of` relève les noms des salons et des serveurs et le serveur ouvert ; `label` en tire les morceaux de la pastille (`Piece` : des mots ou une icône), comme le client web de Discord. `#` est l'icône de salon, `›` le chevron, `💬` l'icône de message :

- même serveur : `#salon` pour un salon, `#salon › 💬` pour un message ;
- autre serveur : `Serveur › #salon` pour un salon, `Serveur › 💬` pour un message ;
- message privé : `nom › 💬` ;
- salon inconnu : `#inconnu` en italique, précédé du serveur quand on le connaît et qu'il n'est pas l'ouvert.

Un lien qui n'est ni un salon ni un message reste une adresse.
