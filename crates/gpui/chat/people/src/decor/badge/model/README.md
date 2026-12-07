# model

## Qui fait quoi

- `badge.rs` : `Badge` et `BadgeKind` : application, tag de serveur, nouveau
  membre, auteur du post, officiel, icône de rôle, propriétaire, boost et
  exclusion temporaire. Le boost porte le texte de son info-bulle.
  `BadgeKind::app` choisit la puce cochée d'une application vérifiée
  (`.botTagVerified_feVUtO`), dans un message comme dans la liste des membres.
