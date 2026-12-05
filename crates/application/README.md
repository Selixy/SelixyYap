# application

- Qui : la logique de l'appli, sans fenêtre ni réseau : l'état (`AppState`), ce que fait chaque `Action` et ce qu'il en sort (`Effect`), et comment chaque `Event` des réseaux le change. Elle tient aussi l'index des instantanés Discord (`discord::Index`).
- Comment : `selixyyap-core` la réexporte sous `selixyyap_core::application` et exécute ses `Effect`. Elle dépend de `common/` et de `protocol/discord` ; la feature `discord` active ce qui touche Discord, `bridges` les autres messageries.
