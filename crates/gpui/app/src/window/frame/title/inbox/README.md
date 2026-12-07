# inbox

Le bouton de la boîte de réception, dans la barre de titre, et le panneau qu'il ouvre (`Action::OpenInbox`), copie du panneau du client web de Discord.

## Qui fait quoi

- `button.rs` : le bouton ; un appui l'ouvre, un appui dessus ou au-dehors le referme. Le panneau est un `Popout` local du kit, accroché sous le bouton par son coin haut droit, `INBOX_DROP` plus bas : le cadre tombe à 36 px du haut de la fenêtre, comme sur Discord.
- `panel.rs` : le cadre de 560 px de large et de 80 % de la hauteur de la fenêtre, l'en-tête (icône, titre, « Tout marquer comme lu » sur l'onglet des non-lus), les onglets soulignés et la liste qui défile.
- `cards/` : les cartes de chaque onglet.

## Comment

L'état vit dans le cœur (`AppState::inbox`, `crates/application/src/inbox.rs`) : les non-lus viennent des salons connus, les mentions de `GET /users/@me/mentions`. Chaque bouton envoie une action du cœur : `InboxTab`, `MarkInboxRead`, `MarkRead`, `OpenFromInbox`, `DeleteMention`.
