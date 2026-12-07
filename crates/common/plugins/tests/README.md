# tests

- `install.rs` : l'import d'un ZIP (dossier entier, refus d'un ZIP sans description et d'un fichier qui n'est pas un ZIP) et l'état d'un plugin.
- `catalogue.rs` : un plugin décrit par son fichier, posé à la main ou importé ; les identifiants refusés ; ce qu'un plugin activé offre.
- `contract.rs` : un faux plugin (script `sh`) : poignée de main, arrêt, environnement et arguments reçus, erreurs. Unix seulement.
- `vanilla.rs` : échoue si un nom de plugin apparaît dans le code hors des tests. `crates/protocol/bridges`, les messageries éteintes, en est exclu.
