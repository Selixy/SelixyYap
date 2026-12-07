# version_hash

Les sept premiers caractères du `VERSION_HASH` de la page du client web, que le pied des réglages
affiche entre parenthèses après le numéro de build, comme le web. Ils se lisent dans la même page
que le numéro de build (`api.rs`, `learn_build_number`). Ils ne sont pas gardés sur le disque :
tant que la page n'a pas été lue pendant ce lancement, le pied ne montre que le numéro.
