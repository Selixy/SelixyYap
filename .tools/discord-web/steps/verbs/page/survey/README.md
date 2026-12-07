# survey

Les relevés de la page du client web.

- `dump.js` : `dump` relève le rectangle et le style calculé de chaque élément visible ;
  `STYLE_KEYS` liste les propriétés relevées, `MAX_ELEMENTS` borne le relevé.
- `menu.js` : `menu` décrit le menu ouvert (le dernier `[role=menu]`), entrée par entrée et
  dans l'ordre : identifiant du web, rôle, libellé, sous-libellé, case cochée, entrée
  désactivée ou rouge, sous-menu, tracés de l'icône, hauteur ; un séparateur est `{separator}`.
- `lang.js` : `lang(code)` rend tous les messages d'une langue (`fr`, `en-US`, `pt-BR`…) :
  il parcourt les chargeurs de langue du client web (`createLoader`), charge par eux le
  fichier de chaque paquet de messages et réunit le tout, clé du client par clé.
- `index.js` : réexporte le tout.
