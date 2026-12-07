# text

La casse des mots affichés, la règle des émojis en images et les polices.

## Qui fait quoi

- `case/` : la casse des mots affichés.
- `emoji/` : la règle des émojis dans le moteur de texte, et `Twemoji`.
- `hover_rule.rs` : `hover_rule`, le soulignement d'un lien, montré au survol de son groupe. C'est un
  filet posé au bas du texte : un `underline()` appliqué au survol ne se dessine pas.
- `font/` : la police de l'interface. `install_fonts` charge les fichiers `ttf` et `otf` du dossier
  `fonts/` du dossier de données (gg sans, extraite par `.tools/extract-fonts` : la police de
  Discord ne se redistribue pas, elle n'est pas dans le dépôt) ; `interface_font` rend « gg sans »
  s'ils sont chargés, la police système sinon. `code_family` rend la police à chasse fixe du code,
  la première installée (« gg mono » d'abord, comme le web) : le code des messages et les codes
  d'invitation.
