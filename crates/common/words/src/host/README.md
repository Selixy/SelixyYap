# host

- `protocol.rs` : `Words` (proposer, apprendre), `Completion`, les champs des demandes
  `suggest` et `learn` (positions en octets). L'enveloppe des lignes est le contrat de
  `selixyyap-plugins`.
- `child/` : le programme lancé.
- `plugins.rs` : `Plugins`. Reçoit les offres (`Offers`) des plugins activés, répond à une
  capacité par le programme qui la déclare, et arrête ceux qui ne sont plus offerts.
- `running.rs` : `Running`, un programme : lancé à la première demande, pas relancé avant 10 s
  après un échec.

Les appels bloquent : la fenêtre les fait sur un fil d'arrière-plan.

`plugin_emojis` (`child/speak.rs`) lance chaque plugin de capacité `emojis`, lit sa liste une fois et l'arrête ; un chemin qui sort de son dossier est écarté (`emoji_list`).
