# boost

L'offre de boost de la fenêtre « Paiement ».

- `command.rs` : répond à `DiscordCommand::BoostOffer` par `Event::BoostOfferLoaded`.
- `offer.rs` : tire un `BoostOffer` des trois réponses. Le prix est annuel si l'abonnement en cours est une formule
  annuelle : supposé d'après l'écran du web, la règle n'a pas été lue dans son code. Le tarif suit le type de Nitro
  du compte (3 pour Classic, 4 pour Nitro), sinon le tarif ordinaire. Un emplacement est libre s'il n'est ni annulé
  ni posé sur un serveur ; son délai d'attente (`cooldown_ends_at`) n'est pas pris en compte.
- `gift.rs` : les prix de la fenêtre « Envoyer un cadeau » (tarif cadeau, type d'achat 1, sinon le tarif ordinaire).

`gift.rs` lit aussi le badge de cadeaux (badge 17 de `GET /users/@me/badges`) et l’essai Nitro en cours
(`trial_id`, `trial_ends_at`). Les essais sont dans `tests/`.
