# worker

- Qui : le côté de l'appli du travailleur de décodage.
- Comment : `link.rs` lance le travailleur (`isolate`, puis à la première demande), lui envoie une demande et le tue s'il meurt ou répond de travers ; `ask.rs` écrit chaque genre de demande (`animation`, `frames`, `sound`), lit sa réponse en bornant les tailles annoncées, et décode dans le processus quand rien n'est isolé. En test, chaque fil de test a son propre travailleur.
