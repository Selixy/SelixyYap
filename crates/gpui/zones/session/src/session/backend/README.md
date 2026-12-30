# backend

Ce que la `Session` fait du backend, par le cœur.

## Qui fait quoi

- `state.rs` : `Link`, les tâches d'écoute, le focus de la fenêtre et le salon affiché en bas.
- `follow.rs` : après chaque action ou évènement, reprend les évènements d'un backend redémarré et la progression de la liaison, abandonne une liaison arrêtée, envoie à chaque backend démarré les réglages que lui seul reçoit, rend au cœur les salons, réactions et stickers retenus et les écrit dans `layout.json`, et vide les sons, notifications et images copiées, qu'aucune partie de la fenêtre ne reçoit encore.
- `pumps.rs` : l'écoute des évènements, par lots, et de la progression de la liaison, par code QR et par mot de passe (deux écoutes, pour que le code reste affiché pendant qu'on tape le mot de passe) ; la fin des évènements du backend arrête le client, celle des évènements des comptes enregistrés (vérification et retrait d'un compte quand aucun n'est connecté, `Effect::SavedAccounts`) ne l'arrête pas.
- `reading.rs` : `offline`, `set_focused` et `visible`.

## La lecture

Un salon n'est lu (`Action::Reading`) que si la fenêtre est au premier plan et que le bas du salon affiché est visible. `Action::WindowFocused` suit le focus de la fenêtre.

## L'aperçu

Une `Session` ouverte sur un client déjà en aperçu est hors ligne : elle écarte `Restore`, `LinkDiscord`, `LinkDiscordToken` et `SignInDiscord`, et n'écrit pas dans `layout.json`.
