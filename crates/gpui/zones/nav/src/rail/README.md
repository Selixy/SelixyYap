# rail

La colonne des serveurs : le bouton des messages privés, les messages privés non lus, les serveurs,
les dossiers et les grands groupes des messageries.

## Qui fait quoi

- `view/` : `Rail`, ses actions et son rendu ; la liste des tuiles s'arrête 16 px sous le haut du panneau du compte et son bas porte le fondu `bottom_fade` du kit (comme le client web).
- `model/` : les lignes tirées de l'état du cœur.
- `draw/` : le dessin des tuiles.
