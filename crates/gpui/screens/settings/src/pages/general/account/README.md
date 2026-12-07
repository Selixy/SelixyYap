# account

La page Compte : Infos du compte (nom d'utilisateur, e-mail, téléphone), Mot de passe et sécurité, Statut du compte, Centre familial, puis Désactive ton compte et Ferme ton compte.

## Qui fait quoi

- `page.rs` : les sections de la page, avec les lignes du nom d'utilisateur et de l'authentification multi-facteurs.
- `contact/` : les lignes de l'e-mail et du téléphone.
- `standing/` : la section Statut du compte.
- `tail/` : le Centre familial et le dernier bloc.

## Pourquoi

Les boutons suivent `.md_F7qvhY.hasText` : 16 px de marge et 100 px de large au moins. Le bouton `Lg` du kit en garde 20, d'où la retouche ici.

Le cœur ne sait pas encore modifier le compte : les boutons « Modifier », « Désactiver le compte » et « Supprimer le compte » ouvrent Discord dans le navigateur.
