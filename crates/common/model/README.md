# model

- Qui : les types que la fenêtre, le cœur et les réseaux se passent. `chat` (salons, messages, personnes, serveurs, images décodées, `Command` et `Event`), `network` (le réseau d'un salon et ce qu'il permet), `discord_ids` (identifiants Discord de salon, serveur et auteur), `mention`, `voice` (l'appel vu par la fenêtre), `bridges` et `social` (ce que se disent la fenêtre et le sidecar).
- Comment : `selixyyap-core` la réexporte sous ses anciens chemins (`selixyyap_core::chat`…). Le cœur donne au modèle de quoi lire les stickers Lottie et les vidéos avec `chat::set_moving_pictures`, comme la fenêtre donne ses tampons d'image avec `chat::set_pixel_buffers`.
