# server

Les pages des réglages d'un serveur, dans l'ordre de la navigation.

## Qui fait quoi

- `server/` : `profile/` (« Profil du serveur »), `engagement/`, `boost/` (avantages de boost) et `ownership/` (transfert et suppression du serveur).
- `moderation/` : `safety/` (« Configuration de la sécurité »), le journal d'audit et les bannissements.
- `people/` : `members/` (« Membres »), `roles/` (« Rôles »), `invites/` (« Invitations » et son dialogue de sécurité) et `table/` (ce que partagent les deux listes).
- `expressions/` : `emoji/` (« Emojis ») et `sticker/` (« Autocollants »).

Le cadre (navigation, page ouverte, champs) vit dans `common/frame/server/`. `mod.rs` réexporte ce que ce cadre appelle.
