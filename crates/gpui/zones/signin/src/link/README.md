# link

La colonne de droite de la page de connexion de Discord : la connexion par code QR (`remote_auth`).

## Qui fait quoi

- `panel.rs` : `link_panel`, selon l'état de la liaison : le carré et « Se connecter avec un code QR », le texte et « Ou connecte-toi avec une clé d'accès » ; une fois scanné, « Regarde ton téléphone ! », « Connexion en tant que … » et « Ce n'est pas moi, recommencer » ; un échec, avec « Actualiser ».
- `square.rs` : le carré du code QR, avec le logo de Discord ; le code est le `Qr` du kit.

## Comment

Le code se demande dès que la page s'ouvre, et un nouveau le remplace quand Discord ferme la liaison, comme sur le web. « Ce n'est pas moi, recommencer » arrête la liaison ; la page en redemande une aussitôt.
