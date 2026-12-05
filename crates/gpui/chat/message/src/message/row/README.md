# row

## Qui fait quoi

- `message.rs` : `Message` et ses réglages : `grouped` (suite d'un même auteur), `fresh`
  (nouveau, pour la mise en avant d'une réponse), `replying` (message auquel on répond).
- `frame.rs` : la rangée (marge de début de groupe, fond, barre, survol, clic droit) et le
  choix de la disposition.
- `quick.rs` : les trois premiers émojis rapides de la barre au survol (`ChatEvent::React`) et leur séparateur.
- `actions.rs` : la barre au survol, boutons de 28 px. Fil et conversation : réagir (`ChatEvent::AddReaction`),
  répondre (`ChatEvent::Reply`), plus (`ChatEvent::Menu`). Recherche, épingles et boîte de
  réception : aller au message (`ChatEvent::Jump`). Aperçu : rien.
