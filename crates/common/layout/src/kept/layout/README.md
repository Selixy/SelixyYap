# layout

## Qui fait quoi

- `base.rs` : `Layout`. `theme` et `custom_themes` : le thème choisi et ceux de la personne ; `open_folders` : les dossiers ouverts du rail, par identifiant ; `collapsed` : les catégories repliées de chaque serveur, par identifiant de serveur (celles des MP sous un identifiant vide ; une catégorie Discord par son salon, les autres par leur titre) ; `pinned` : les MP épinglés, le premier épinglé d'abord ; `archived` et `archive_folder` : ce qui est archivé sur cet appareil ; `members_hidden` et `profile_panel_hidden` : la liste des membres et le profil d'un MP masqués ; `system_title_bar` : la barre de titre du bureau (sans choix, le bureau décide) ; `zoom`, `placement` et les largeurs : la forme de la fenêtre.
- `placement.rs` : `Placement`, la taille de la fenêtre hors plein écran, sa place et son agrandissement, dans les unités du bureau.
- `sticker.rs` : `KeptSticker`, un sticker envoyé ou gardé sur cet appareil (`format` est le `format_type` de Discord, `uses` ses envois).
