# Spelling

Le champ de saisie de la zone de conversation et celui du panneau de fil
soulignent d'une ligne ondulée rouge les mots qu'aucun dictionnaire ne connaît,
comme le client de Discord. Aucune suggestion ni « Ajouter au dictionnaire » dans le menu du clic droit : ce sera
un plugin.

## How it checks

`crates/common/spell/` vérifie les mots avec des dictionnaires hunspell lus par
[`spellbook`](https://crates.io/crates/spellbook) (aucune bibliothèque système).
Un mot est juste si une langue choisie le connaît, ou s'il est dans
`spell_words`. Liens, mentions, `:emoji:`, `#salons`, `/commandes`, code entre
accents graves, mots collés à un chiffre et capitales seules ne sont pas
vérifiés. Le mot que la personne est en train de taper (curseur à sa fin)
n'est pas souligné.

Le dessin est un réglage du champ du kit, `TextInput::spelled()`
(`crates/gpui/kit/.../text_input/spelling/`) : le champ garde ses mots fautifs
et ne revérifie que lorsque son texte ou les réglages changent ; l'ondulé est
un soulignement de ligne de texte (`UnderlineStyle::wavy`) en couleur de
danger, sans allocation de plus à chaque image.

## Dictionaries

Lus dans `SELIXYYAP_DICTIONARIES`, puis `hunspell`, `myspell` et
`myspell/dicts` sous chaque dossier de `XDG_DATA_DIRS` (`/usr/share` par
défaut) et `~/.local/share/hunspell`. Le fichier d'une langue est `fr_FR.dic`
pour le français, `en_US.dic` pour l'anglais, sinon le premier de ses régions.

## The menu

Le clic droit d'un champ reprend le menu de l'application de bureau de Discord : Correcteur (case, la vérification orthographique) et Langues (un lien vers l'article d'aide de Discord, visible tant que la vérification est active), puis Couper et Copier sous une sélection, Coller, Coller en tant que texte simple. La saisie de la conversation y ajoute en tête Suggestions > Commandes slash (case, la liste des commandes à la frappe de `/`) et Bouton Envoyer un message (case, un bouton d'envoi à droite du champ).

## The settings

Réglages, Langue et heure : Vérifier l'orthographe (activé tant qu'on ne l'a
pas coupé, `spellcheck`). Les langues vérifiées (`spell_languages`) sont celle
de l'interface et l'anglais tant qu'aucun choix n'a été fait. Les réglages
atteignent le vérificateur par `Prefs::apply_spelling`, au démarrage et à
chaque changement.
