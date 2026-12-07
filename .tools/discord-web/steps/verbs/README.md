# verbs

Un verbe est une fonction `(contexte, texte)` : le contexte porte `send`, `evaluate` et `out`
(le dossier des captures), le texte est le reste de l'étape.

- `browse.js` : `nav`, `wait`, `viewport`, `eval`, `token`.
- `capture.js` : `shot`, `snap`, `menu`, `lang`.
- `input/` : la souris et le clavier.
- `page/` : les fonctions qui s'exécutent dans la page.
- `index.js` : la table `verbs`, verbe par nom.

Ajouter un verbe : l'exporter d'un de ces fichiers sous le nom de l'étape, et l'ajouter à la
table du README de `discord-web`.
