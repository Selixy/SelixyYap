# cards

Les cartes de la boîte de réception, au dessin de Discord (`box_0JZW4Z`, `channelHeader_8ZcKCk`).

## Qui fait quoi

- `card.rs` : la boîte arrondie et son en-tête : icône du serveur ou avatar, chevron, nom du salon avec son serveur et sa catégorie, boutons secondaires.
- `mentions.rs` : une carte par mention récente, avec « Aller au message », « Marquer comme lu » et le message dessous.
- `unreads.rs` : une carte par salon non lu, avec « Marquer comme lu ».
- `empty.rs` : l'onglet vide, titre et texte de Discord.

## Comment

Un clic sur le nom ouvre le salon ou le message et ferme le panneau. Le message d'une mention se dessine avec `Message` de `selixyyap-chat`, sur la surface `Inbox`.
