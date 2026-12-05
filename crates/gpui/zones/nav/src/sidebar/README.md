# sidebar

La barre latérale : les salons du serveur choisi ou la liste des messages privés, avec l'en-tête.
Les fils sont reliés par un trait à leur salon.

## Qui fait quoi

- `view/` : `Sidebar`, ses actions et son rendu.
- `model/` : les lignes tirées de l'état du cœur.
- `draw/` : le dessin de l'en-tête et des lignes.

L'en-tête d'un serveur porte le bouton d'invitation ; la liste d'un serveur commence par les entrées du haut du client web : la barre « Objectif de Boost » quand elle est affichée, « Événements » (« 1 événement », « N événements » avec des événements à venir, ou le droit d'en créer), « Salons et rôles » ou « Chercher des salons » (serveur communautaire, selon l'accueil des nouveaux membres), « Membres » (serveur communautaire, droits de modération) et « Boosts de serveur » (sans la barre), puis un trait.

Au survol, la ligne d'un salon montre ses outils dans l'ordre du client web : « Ouvrir la discussion » (salon vocal qui a son textuel), « Inviter dans le salon », « Modifier le salon », chacun selon les choix permis (`channel_tools`).
