# clyde

Le message local « Clyde » que le client web écrit quand Discord refuse un envoi.

- `reason.rs` : le texte de chaque code de refus (table `eK` de `sendClydeError`,
  `sendExplicitMediaClydeError`).
- `refusal.rs` : l'erreur d'un envoi et le Clyde qu'elle donne.
- `row.rs` : la ligne affichée (auteur et avatar de `createBotMessage`, éphémère), et
  `push_rows` qui l'ajoute à la liste du salon.

Le message qui a échoué reste en rouge et Clyde le suit. « Rejeter le message » retire
Clyde seul. Les codes 20016 (mode lent), 200000 et 200001 (AutoMod) ne donnent pas de
Clyde, comme dans `_sendMessage` du web. Une panne réseau non plus : le web n'en écrit
que pour une réponse 4xx qui porte un code.

Ne sont pas couverts : les émojis refusés avant l'envoi (`validateMessage`), les échecs
de commandes et de composants, le texte des forums pour 160006 et celui d'un MP avec un
bot pour 50278.
