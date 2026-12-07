# header

L'en-tête de la conversation : le salon ou la personne, le sujet et la barre d'outils.

## Qui fait quoi

- `header.rs` : `Header`, son suivi de la session, la recherche et le bouton des membres.
- `facts.rs` : ce que l'en-tête montre, lu dans l'état : dans un message privé à deux, le statut personnalisé de la
  personne à côté de son nom et son identifiant dans le champ de recherche (« Rechercher identifiant »).
- `anchors.rs` : `HeaderAnchors`, les coins des boutons des fils et des épinglés, partagés avec
  leurs popouts (crate side) par l'espace de travail.
- `view/` : le dessin.

## Comment

Les épinglés envoient `ShowPins`, la recherche envoie `Search`, les membres émettent
`ConversationEvent::Members`.
