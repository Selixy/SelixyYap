# activity

- `about.rs` : `ActivityAbout`, la fenêtre « À propos de l'activité récente », ouverte par la roue dentée de l'en-tête « Activité » de la liste des membres (`Action::ActivityAbout`). Sans bouton : on la ferme par la croix ou Échap, comme sur le web.
- `lines.rs` : les quatre lignes de « Ce que tu peux faire » (icône à gauche, texte atténué), dans l'ordre du web : amis, conversation, profil, confidentialité.
- `links.rs` : les deux liens de la dernière ligne. « confidentialité des activités » envoie `Action::ShowUserSettingsPage` : le cœur ferme la fenêtre et demande la page, que l'écran des réglages ouvre, comme le web (module 643460). « découvres-en plus » ouvre dans le navigateur l'article du web (`MEMBER_LIST_ACTIVITY_FEED`, 22045487931799), dans la langue de la fenêtre.
