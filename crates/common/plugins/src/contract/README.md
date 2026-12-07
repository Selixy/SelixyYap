# contract

Le contrat entre SelixyYap et un plugin, version 1. La page pour qui écrit un plugin est `docs/plugins/writing.md`.

- `capability.rs` : `CONTRACT` (la version) et `Capability`, ce qu'un plugin sait faire et donc ce qu'il reçoit.
- `launch.rs` : `command`, la seule façon de lancer un plugin : `--data <dossier>`, les trois flux, et un environnement vidé.
- `message.rs` : les lignes envoyées, dont `hello` et `cancel`.
- `reply.rs` : `reply` lit une ligne reçue, `welcome` juge la réponse à `hello`.

## Pourquoi

- L'environnement est vidé puis rempli d'une courte liste : rien de ce que porte SelixyYap (jeton, bus de session, `HOME`) ne passe par là. Ce n'est pas un bac à sable : le programme garde les droits de la personne.
- La version se lit dans le champ `protocol` et `capabilities` est facultatif : un programme écrit pour le premier protocole de mots répond `protocol: 1` sans `capabilities`. Cette tolérance est tout ce qu'il faut pour l'accepter : ses messages `suggest` et `learn` sont ceux du contrat.
- `learn` est une capacité à part : le texte des messages envoyés ne va qu'au plugin qui la demande.
- Une réponse qui porte un autre `id`, ou `id: null`, est ignorée : l'appelant attend jusqu'à son délai.
