# zones

Les zones de la fenêtre GPUI.

## Qui fait quoi

- `session/` : le client, partagé par les zones.
- `signin/` : l'écran de connexion.
- `nav/` : le rail des serveurs et la barre latérale.
- `conversation/` : l'en-tête, les messages et le composeur.
- `side/` : les membres, la recherche, les épinglés, la carte d'une personne, les fils, les forums
  et la visionneuse.

## Comment

Chaque zone est une vue GPUI qui reçoit l'`Entity<Session>`, l'observe, et lui envoie ses actions.
