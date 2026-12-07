# `voter_tips.rs`

L'infobulle des votants d'une réponse de sondage passe par le même chemin que
celle d'une réaction (`HoverReaction`, trois noms, gardés tant que le compte ne
change pas). Seule la clé change : `voter_key` la préfixe d'un saut de ligne,
qu'aucun émoji ne contient. Une réponse sans vote n'a pas d'infobulle, comme
sur le web.
