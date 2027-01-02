# catalog

- `plugin.rs` : `Plugin` (identifiant, nom, description, programme sans extension, capacités, dossier de sa description).
- `manifest.rs` : lire un fichier de description `<programme>.plugin.json`, et dire où il se trouve pour un programme.
- `messenger.rs` : `Messenger`, ce qu'une messagerie dit de son réseau (préfixe, logo, archive, groupes qu'on quitte).
- `discover.rs` : `catalogue`, les plugins décrits dans `<données>/plugins/` et ses dossiers ; `description_of`, celle d'un programme gardé.

Aucune liste de plugins n'est écrite dans le code : un plugin se fait connaître par son fichier.

L'identifiant est la clé du plugin dans `layout.json` et le nom de son dossier `plugins/<id>/` : seuls `a-z`, `0-9` et `-` passent. Entre deux descriptions du même identifiant, la première trouvée compte.
