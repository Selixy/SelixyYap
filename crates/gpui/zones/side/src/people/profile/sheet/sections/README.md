# sections

## Qui fait quoi

- `about.rs` : le titre d'une rubrique (graisse 500 dans la modale, 600 dans le panneau et la carte), l'attente ou la note d'un profil, la dernière connexion et les dates.
- `activity/` : les cartes d'activité.
- `roles.rs` : `roles`, les rôles en pastilles.
- `connections.rs` : `connections`, la rubrique « Connexions » de la fenêtre de profil : une ligne de 24 px par compte, l'icône de la plateforme (récupérée, `connections/<type>.png`) sur une tuile blanche, le nom, et la flèche quand le compte a une adresse, qui s'ouvre au clic. Au survol d'un tel lien, le nom est souligné, comme sur le web. Les comptes d'application (Battle.net, Riot) du web ne sont pas dans le modèle.
