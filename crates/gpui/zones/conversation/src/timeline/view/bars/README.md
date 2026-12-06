# bars

Les bandeaux posés sur la liste des messages, repris du client web de Discord.

## Qui fait quoi

- `present.rs` : « Tu consultes d'anciens messages », centré à 36 px au-dessus du bas
  de la liste, quand la conversation est détachée du présent (historique ancien chargé,
  saut vers un message). Tout le bandeau ramène au présent ; pendant le retour, trois
  points pulsent à la place du bouton.
- `unread.rs` : le bandeau des nouveaux messages, collé en haut de la liste, couleur de
  l'accent, quand le premier message non lu est au-dessus de la vue et que le salon
  n'est pas lu. À gauche il saute au premier non lu ; « Marquer comme lu » marque le
  salon lu. `watch_unread` redessine seulement quand ce message passe au-dessus ou
  au-dessous du haut de la vue.
- `since.rs` : « N nouveaux messages depuis 21:52 », ou « depuis le … à … » un autre jour.
