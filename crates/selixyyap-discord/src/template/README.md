# template

Les modèles de serveur (« Modèle de serveur »).

- `api.rs` : les routes `/guilds/{serveur}/templates` (liste, création) et `/templates/{code}`
  (`PATCH` renomme, `PUT` synchronise, `DELETE` supprime).
- `tests.rs` : les routes contre un faux serveur ; rien n'est envoyé au vrai compte.
