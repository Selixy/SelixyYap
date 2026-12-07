# messaging

La page Permissions de messagerie, dans l'ordre du client web : Filtres de contenu, Filtres de spam, Permissions de messages privés (MP), Permissions des demandes d'ami, Messagerie dans les jeux connectés, Ignorer et bloquer.

## Qui fait quoi

- `page.rs` : la liste des sections de la page.
- `privacy/` : filtres de contenu (`content/` : contenu sensible, interrupteurs de limite d'âge, lien vers Apparence), filtres de spam, MP (par serveur ou pour tous) et demandes d'ami, lus et écrits par les réglages du compte.
- `games/` : l'état vide des jeux connectés et la rangée vers les applications autorisées.
- `blocked/` : les comptes bloqués et ignorés, avec leur bouton pour annuler.
