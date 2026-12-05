# accounts

« Gérer les comptes », la fenêtre des comptes enregistrés, ouverte par « Gérer les comptes » sous « Changer de compte » sur la carte du compte. Copie de celle du client web de Discord.

## Qui fait quoi

- `dialog.rs` : `Accounts` : la modale à barre d'actions de Discord (titre, phrase, croix), la liste des comptes sur un fond arrondi, « Ajouter un compte » (bouton secondaire, grisé à cinq comptes, avec la phrase de Discord sur la limite) et le menu ouvert.
- `rows.rs` : une ligne : l'avatar de 40 px, le pseudo, « Compte actif » en vert sous le compte en cours ; « Connexion » bascule sur un autre compte ; le bouton « … ».
- `menu.rs` : le bouton « … » et son menu, posé au point du clic comme sur le web : « Déconnexion » (en rouge) retire le compte.

## Comment

« Ajouter un compte » ouvre la page de connexion par-dessus la fenêtre, sans déconnecter le compte actif. Mesures, couleurs et textes relevés sur le client web.
