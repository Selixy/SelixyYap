# `poll_votes.rs`

Le vote s'affiche avant la réponse de Discord, comme le client web (module 180662 : application
optimiste des votes, puis envoi). Un refus remet les réponses d'avant (`Done::VoteRefused`) et
envoie `Event::VoteRefused` avec la raison que dirait le web (`refusal_reason`) : la fenêtre ouvre
alors la même alerte que le web (`conversation/overlay/dialog/refusal/`).

`Message::vote` ignore un vote à soi déjà compté : l'écho `MESSAGE_POLL_VOTE_ADD` de la
passerelle ne compte donc pas deux fois.
