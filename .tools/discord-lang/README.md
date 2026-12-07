# discord-lang

Remplit les fichiers de langue (`translations/<code>/LC_MESSAGES/selixyyap-ui.po`) avec les
textes des fichiers de langue de Discord, pour toutes ses langues.

## Qui

- `__main__.py` : l'entrée, choisit la commande.
- `messages/` : les messages de Discord, relevés par `.tools/discord-web` (`lang CODE`).
- `catalog/` : la lecture et l'écriture des fichiers `.po`.
- `pairing/` : la table qui relie nos identifiants aux clés de Discord, et la génération.
- `common/` : les chemins.

## Comment

```
.tools/discord-web/index.js run langues 'lang en-US'
.tools/discord-web/index.js run langues 'lang fr'        (une langue par appel)
python3 .tools/discord-lang match
python3 .tools/discord-lang generate
```

- Le relevé écrit `.tools/cache/discord-web/langues/CODE.lang.json` : chaque message a la clé
  de 6 caractères du client web et son texte en morceaux.
- `match` relie un identifiant à la clé de Discord qui porte le même texte anglais
  (`translations/en`), quand toutes les clés candidates se lisent pareil dans toutes les
  langues relevées. Il ne touche pas aux paires déjà dans `translations/discord-keys.tsv` et
  écrit les cas ambigus dans `.tools/cache/discord-lang/ambiguous.tsv`.
- `generate` écrit, pour chaque langue relevée, le texte de Discord de chaque identifiant
  relié, et la liste de ce qu'il a changé dans `.tools/cache/discord-lang/changes-CODE.tsv`.
- `translations/discord-keys.tsv` : une ligne `identifiant<TAB>clé de Discord`. Une ligne sans
  clé dit que le texte est à nous : il n'est jamais relié ni réécrit. Un cas ambigu se tranche
  en écrivant sa ligne à la main.

Quand Discord change ses textes : refaire le relevé des langues, puis `generate`.

Seuls les textes sans variable sont traités : un message de Discord qui porte une variable,
du gras ou un pluriel est laissé de côté, comme un texte à nous qui contient `{`.

## Pourquoi

- Les fichiers de langue de Discord servent de source, et se reprennent à chaque changement
  de Discord : la maintenance en est allégée.
- La mise à jour se lance à la demande et les `.po` restent dans le dépôt : la compilation ne
  dépend pas du réseau.
