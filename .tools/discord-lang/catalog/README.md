# catalog

- `read.py` : `texts(chemin)` rend les entrées simples d'un `.po` (un identifiant, un texte
  sur une ligne, sans contexte ni pluriel).
- `write.py` : `put(chemin, textes)` remplace le texte d'un identifiant ou l'ajoute à sa place
  alphabétique, garde les commentaires de l'entrée, et rend ce qui a changé.
- `quoting.py` : `quote` et `unquote`, pris dans `scripts/i18n` pour n'être définis qu'une fois.
- `__init__.py` : réexporte `texts` et `put`.
