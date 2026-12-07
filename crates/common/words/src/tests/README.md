# tests

- `scripted.rs` : de faux plugins en `sh` (Unix) : chacun ne reçoit que les messages de ses
  capacités, un programme qui salue sans `capabilities` complète quand même, une demande sans
  réponse est annulée, et sans offre rien ne tourne.
- `real.rs` : un vrai programme de mots à travers l'hôte, ignoré sans `SELIXY_FAST_WRITE_BIN`.
- `support.rs` : écrire le faux programme et sa description.
- `emojis.rs` : un faux plugin d'émojis : seuls les fichiers de son dossier sont gardés, et sans la capacité il n'est pas lancé.
