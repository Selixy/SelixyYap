# ownership

Le dialogue de transfert et de suppression du serveur (propriété).

## Qui fait quoi

- `dialog.rs` : `ownership_dialog`, la modale selon `Ownership`, et `sentence`, un texte à valeurs `{}` dont les noms sont en gras.
- `delete.rs` : le corps de la suppression, avec la saisie du nom du serveur quand le compte n'a pas de double authentification.
- `transfer.rs` : le corps du transfert, soit la confirmation (visages, avertissement, case d'accord), soit le code reçu par courriel avec « renvoyer le code ».
- `fields.rs` : `ownership_fields`, les champs de texte du nom (suppression) et du code (transfert), qui envoient `OwnershipInput::Type`, et `Confirm` à l'entrée.

La ligne « Supprimer le serveur » de la navigation (`frame/nav.rs`) envoie `OwnershipInput::Delete`. Échap annule par `server_cancel`.
