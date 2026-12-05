# panel

Le panneau de gauche de l'éditeur de profil, comme celui du client web : le choix du profil et les
rubriques de personnalisation, chacune faite de tuiles carrées.

## Qui fait quoi

- `mod.rs` : `left_panel`, le panneau, et `switcher`, le choix entre profil principal et profil du serveur.
- `tile.rs` : `tile`, la tuile cliquable, `section`, son titre, et `row`, une rangée de tuiles.
- `account.rs` : plaque nominative, avatar et décoration, style du pseudonyme.
- `look.rs` : thème et bannière (avec les champs de couleur), effet de profil et cadre.

## Comment

- La tuile de l'avatar et celle de la bannière ouvrent le choix d'un fichier.
- Les tuiles de plaque, décoration, style, effet et cadre ouvrent la boutique Discord.
