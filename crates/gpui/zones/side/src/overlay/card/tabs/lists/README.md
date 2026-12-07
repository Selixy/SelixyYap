# lists

Les amis et les serveurs en commun, une ligne de 48 px chacun, sans fond.

## Qui fait quoi

- `row.rs` : la ligne : image, nom, ligne du dessous.
- `friends.rs` : un ami en commun : pastille de statut, décoration, style du nom, tag de serveur et statut
  personnalisé ou activité.
- `servers.rs` : un serveur en commun et, dessous, le surnom que la personne y porte.

## Pourquoi

La réponse du profil ne donne d'un ami en commun que son nom et son avatar. Un ami en commun étant un ami du
compte, le reste vient de la liste d'amis déjà tenue (`state.friends`), sans requête de plus. Les réglages qui
coupent décorations, styles et tags valent ici aussi.

La liste des amis commence 2 px sous le haut de l'onglet (`PROFILE_MUTUAL_FRIENDS_TOP`), pour que la première
ligne tombe où le web la pose.
