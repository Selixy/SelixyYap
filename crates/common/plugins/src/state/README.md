# state

- `kept.rs` : `Kept`, la valeur de `plugins.<id>` dans `layout.json` : le programme trouvé à l'ajout et l'interrupteur.
- `status.rs` : `status`, d'où en est un plugin : non ajouté, fichier absent, ajouté, activé.
- `switch.rs` : `switch`, l'interrupteur : en activer un éteint les autres plugins de la même capacité, car un seul peut y répondre.
- `offers.rs` : `Offers`, ce que les plugins ajoutés et activés apportent : seul un programme présent, accompagné d'une description au même identifiant, offre ses capacités. Sans entrée activée, aucun fichier n'est lu.
