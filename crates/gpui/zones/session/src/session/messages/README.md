# messages

Ce que la session apporte aux messages.

## Qui fait quoi

- `chat.rs` : le `ChatContext` d'une surface et la réponse aux `ChatEvent`.
- `pictures.rs` : les images demandées par les messages.
- `tip.rs` : les délais de l'infobulle d'une réaction, comme le client web : elle s'ouvre 500 ms après l'entrée sur la pastille et se ferme 200 ms après la sortie de la pastille ou de la bulle ; revenir sur l'une ou l'autre dans ce délai la garde ouverte.
- `requests.rs` : `Request`, ce qu'une zone demande à une autre (ouvrir les réglages).
