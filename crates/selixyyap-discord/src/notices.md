# notices.rs

Les notifications que le compte reçoit (page Notifications) : les champs de `notifications` (7), sauf
« des personnes que je connais commencent à streamer », qui est `voice_and_video.stream_notifications_enabled`.
Tous les interrupteurs sont allumés tant qu'ils ne sont pas écrits.

À ne pas confondre avec `notify_friends_on_come_online` (25) et `notify_server_members_on_go_live` (26),
qui règlent ce que les autres reçoivent à propos du compte (page Confidentialité des activités). La page
Notifications les écrivait à tort. Les numéros viennent des définitions protobuf du client web.
