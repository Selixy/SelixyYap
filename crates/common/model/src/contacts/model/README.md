# contacts/model

- `contact.rs` : `Account` (un réseau et l'identifiant du compte : l'id d'un ami Discord, ou celui de la conversation d'une messagerie) et `Contact` (la fiche).
- `profile.rs` : `AccountProfile`, le profil d'un compte (nom, photo, bannière, badges), `ProfileSource` qui le fournit, et `identity` qui en tire le nom, la photo, la bannière et les badges d'une fiche.

Pourquoi : une seule abstraction « profil d'un compte » ; Discord est la seule source riche aujourd'hui, un autre réseau n'a qu'à fournir la sienne.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `contact.rs`

A contact card and the accounts it gathers.

### `mod.rs`

The card, its linked accounts and the identity they give it.

### `profile.rs`

What an account shows of its person, and the card that follows from it.
