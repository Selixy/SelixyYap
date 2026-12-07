# audit_title

La phrase en tête d'une entrée du journal d'audit (« **alice** a épinglé un message de **bob** dans **#général** »).

## Qui fait quoi

- `title.rs` : `title`, qui choisit la phrase de l'action et y place les noms ; `Names` porte les noms déjà résolus par `audit_log.rs` (auteur, cible, salon, jour d'une récurrence, membre déplacé).
- `table.rs` : les clés de traduction, par action (`SENTENCES`) et pour les cas à part (comptes, déplacements, AutoMod sur le profil).
- `kinds.rs` : la variante selon le type du salon ou du fil créé, ou de ce qui est mis en avant sur l'Accueil.
- `said.rs` : `Piece` (texte, gras, date), `said` qui découpe une phrase traduite autour de `{0}`…`{5}` et met chaque valeur en gras, `counted` (« un message » / « 3 messages ») et `number`.

## Pourquoi

Le client web compose ces phrases depuis son catalogue (une phrase entière par action, les noms en gras). Les textes anglais et français des `.po` sont ceux du bundle de Discord, relevés tels quels : le français garde les espaces insécables de Discord (« 3 messages »). Trois phrases n'existent pas dans le bundle (AutoMod qui signale ou met en quarantaine pour le profil, « made changes » d'une action inconnue) : elles gardent leur anglais, sans traduction française.

Les comptes suivent la règle « =1 » de Discord : 1 prend la forme au singulier, tout le reste le pluriel ; pour « # action » et « # utilisateur », Discord prend la règle cardinale, qui ne diffère en français que pour 0, jamais montré.

Les lignes de détail d'une entrée restent construites en anglais dans `audit_log.rs`.
