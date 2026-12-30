# selixyyap-i18n

Les textes de l'interface et leur traduction, l'heure et les dates affichées, et les raccourcis clavier.

## Modules

- `i18n` : les langues de l'interface, les 32 que Discord propose, et les mots que Rust écrit dans chacune. Les traductions se lisent dans `translations/<locale>/LC_MESSAGES/selixyyap-ui.po`, sinon dans les textes intégrés au programme (`set_built_in`).
- `i18n_plugins` : les traductions que chaque plugin livre dans son dossier `lang/`, lues au démarrage des plugins et quand l'un est ajouté ou activé.
- `clock` : les heures et les dates des messages, dans le fuseau local et le format de date choisi.
- `reaction_words` : la phrase de l'infobulle d'une réaction (« X, Y et N autres ont réagi avec :nom: ») comme un texte et les plages des pseudos, à mettre en gras, pour que chaque fenêtre le mette en forme pareil.
- `keybinds` : les touches d'un raccourci, l'action qu'il lance, les liaisons enregistrées dans `layout.json`, l'enregistreur qui prend une nouvelle liaison et le statut de l'endroit où elle marche.

## Utilisation

Le crate n'est pas publié. `selixyyap-core` le réexporte module par module, donc `selixyyap_core::i18n`, `selixyyap_core::clock`, etc. restent valables.

La feature `discord` active les horodatages Discord de `clock`, à travers `selixyyap-discord`.
