# .tools

- Qui : `i18n-inventory` (inventaire des textes traduits du code, dans `translations/strings.tsv`) et `i18n-convert` (passage des textes traduits du code aux identifiants, comme `settings.plugins.search`).
- Comment : `.tools/i18n-inventory` écrit l'inventaire sans modifier le code ; `.tools/i18n-convert` donne un rapport, et `--apply` réécrit les sources.
- `extract-fonts` : copie gg sans, la police du client Discord, depuis le cache de l'appli Discord officielle du poste vers `fonts/` du dossier de données de SelixyYap (`~/.local/share/selixyyap/fonts/`, ou un dossier donné en argument), en `ttf` via `woff2_decompress`. Elle ne se redistribue pas : la fenêtre la charge si elle est là et garde la police système sinon. `.tools/extract-fonts [CACHE] [DOSSIER]`.
- `discord-web/` : captures et mesures de référence du client web officiel de Discord, dans un Chromium sans affichage piloté par son port de débogage ; mode d'emploi dans `discord-web/README.md`. `.tools/discord-web/index.js run NOM 'nav URL' 'snap ÉCRAN'`.
- `discord-lang/` : remplit les fichiers de langue avec les textes des fichiers de langue de Discord, relevés par `discord-web` ; mode d'emploi dans `discord-lang/README.md`. `python3 .tools/discord-lang match`, puis `generate`.
