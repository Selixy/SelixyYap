# act

- `perform.rs` : l'action envoyée au cœur pour un choix, ou le texte copié. « Copier
  l'identifiant » copie celui de la personne quand le menu est celui de son MP (le client web
  dit « Copier l'identifiant de l'utilisateur ») ; « Copier l'identifiant du salon »
  (`CopyChannelId`) copie celui du MP lui-même.
- « Quitter le groupe » demande d'abord (`Action::AskLeaveGroup`), comme le client web.
- `fold.rs` : `Folding`, ce qui se replie sur cet appareil seulement : une catégorie de la liste
  des salons (`toggle`, case cochée quand elle est repliée) et toutes les catégories, ou tous les
  dossiers du rail (`fold_all`). Le cœur ne propose jamais « Réduire la catégorie », « Réduire
  toutes les catégories » ni « Fermer tous les dossiers » : la barre latérale et le rail les
  offrent par `Folding`, puisqu'eux seuls savent ce qui est replié. Comme le client web,
  « Réduire toutes les catégories » disparaît quand toutes le sont, « Fermer tous les dossiers »
  quand aucun dossier n'est ouvert.
- `events.rs` : le menu de la ligne « Événements » : les évènements à venir du serveur.
