# contacts

Les fiches de contact : une fiche est une personne qui regroupe ses comptes liés (Discord, WhatsApp, Messenger, Instagram, LinkedIn). Les fiches sont locales : la fenêtre les garde dans `layout.json`, jamais dans les comptes des messageries.

- `model/` : la fiche, le compte lié, le « profil d'un compte » (l'abstraction que chaque réseau pourra remplir) et l'identité qui en résulte.
- `book/` : le carnet (les fiches et les suggestions ignorées) et ce qu'on y fait : créer une fiche à partir d'un compte, lier, délier, compte principal, nom, fusionner, supprimer. Une fiche ne se crée jamais à vide.
- `suggest/` : les propositions de fusion, classées par confiance (même numéro, même nom, même prénom).

Pourquoi : à compléter.

## Notes des fichiers

Les commentaires de documentation du code, repris tels quels (en anglais).

### `mod.rs`

The contact cards: people who gather their accounts on several
messengers, kept on this device. See README.md.
