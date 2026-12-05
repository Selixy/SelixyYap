# social

Ce que les messageries disent des comptes bloqués et des demandes d'amitié, gardé tel quel (non persistant : les messageries en sont la source).

- `model.rs` : `Capability` (block, requests), `Direction`, `Entry`, `Request` et `SocialEvent`, l'événement que l'acteur des messageries envoie à l'application.
- `state.rs` : `Social`, l'état par messagerie ; `supports` dit si une messagerie accepte une action (tout, tant qu'elle n'a rien annoncé ni répondu `unsupported`).
- `tests.rs` : les tests de l'état.

Pourquoi : à compléter.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `mod.rs`

Who each messenger blocks and who has asked to be a friend, kept as the
messengers say it, in every build. See README.md.

### `model.rs`

The blocked accounts, the friend requests and what each messenger can do.

### `state.rs`

What the application keeps of the blocked and the requests, by messenger.
