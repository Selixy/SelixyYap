# language

La page Langue et heure des réglages utilisateur.

## Qui fait quoi

- `page.rs` : `language_sections`, la page : la langue de l'application (liste déroulante
  partagée `select_with`, le drapeau de la langue choisie devant son nom natif, comme le champ
  du web), le format de l'heure (Automatique, 12 heures, 24 heures) et la vérification de
  l'orthographe.
- `flags.rs` : `flag`, l'émoji du drapeau d'une langue (lettres régionales du pays), dessiné en
  Twemoji de 27 px (`LANGUAGE_FLAG`, largeur de `.flagImage_ykCVnh`), dans une case
  de 32 px (`flag_room`, `.leading_o2hjBM`).
- `spelling.rs` : l'interrupteur « Vérifier l'orthographe ».

## Pourquoi

Le web dessine ses drapeaux avec ses propres images (`flagImage_ykCVnh`, 27 x 18) : elles ne
sont pas copiées ici, l'émoji Twemoji du pays les remplace. Le pays de chaque langue est celui
de son code (« uk » : Ukraine) ; seul le drapeau français a été vu sur le web, la liste ouverte du
web n'a pas pu être relevée. L'espagnol d'Amérique latine (`es-419`) a sur le web un drapeau à
lui, sans émoji : il n'a pas de drapeau ici.

Le champ de langue fermé montre à droite le nom localisé (`.localizedName_ykCVnh`) : la langue
choisie est celle de l'interface, son nom localisé est donc son propre nom. Les formats d'heure sont
espacés de 36 px, comme `.group_oJuRbG`.

Manques : le nom localisé est gris chez nous et clair sur le web, et les drapeaux manquent dans les
lignes de la liste ouverte.
