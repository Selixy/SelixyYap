# checkout

La fenêtre « Paiement », première étape, ouverte par « Booster le serveur » du bandeau des autocollants.

- `dialog.rs` : la fenêtre, « Annuler » et « Continuer ». « Continuer » ouvre la page des boosts du serveur dans le
  navigateur : l'étape « Vérification » du web ne peut pas être relevée sans risquer un achat, elle n'est pas
  reproduite et l'application n'achète rien.
- `plan.rs` : le fil des étapes, la présentation, les boosts inutilisés et le rabais Nitro.
- `amounts.rs` : le nombre de boosts, le prix de chacun, le sous-total.
- `money.rs` : le prix suivi de sa période ; le montant s'écrit avec `selixyyap_core::money`.

L'offre vient de Discord à chaque ouverture (`ServerSettings::boost_offer`).
