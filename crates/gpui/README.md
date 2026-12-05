# gpui

La fenêtre GPUI de SelixyYap, lancée par le programme `selixyyap`.

## Qui fait quoi

- `app/` : le programme, qui relie le client et assemble les zones.
- `constants/` : les icônes et les émojis (images Twemoji), une seule source.
- `kit/` : le thème et les éléments génériques (pages, panneaux, boutons, menus).
- `chat/` : le rendu des messages, un seul module pour tous les contextes.
- `zones/` : les zones de la fenêtre.

## Pourquoi

Priorités : batterie et RAM, et un code aux règles de Selixy. Le cœur est gardé, la fenêtre est réécrite zone par zone. Les classes des éléments se calquent sur celles du client Discord.
