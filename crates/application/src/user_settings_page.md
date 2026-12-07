# user_settings_page

`UserSettingsPage` nomme une page des réglages utilisateur qu'un autre écran demande à ouvrir.
`Action::ShowUserSettingsPage(Some(page))` ferme la fenêtre « À propos de l'activité récente » et
garde la demande dans `AppState::user_settings_page` ; l'écran des réglages s'ouvre sur la page puis
renvoie `None` pour la consommer. Seules les pages demandées de l'extérieur sont listées.
