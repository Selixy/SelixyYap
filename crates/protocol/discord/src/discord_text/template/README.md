# template

Les modèles de serveur.

- `command.rs` : charge la page, enregistre le titre et la description, et répond à
  `DiscordCommand::ServerTemplate` (créer, synchroniser, supprimer) par `ServerSettingsSaved`.
- `parse.rs` : lit un modèle de la réponse de Discord. La page n'en montre qu'un, le premier.
