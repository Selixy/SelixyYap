# text_input

`TextInput`, une `Entity` : focus, curseur, sélection (clavier et souris), presse-papiers, saisie composée (IME), une ligne ou plusieurs.

## Qui fait quoi

- `model/` : l'état, son texte et ses évènements.
- `edit/` : les touches, le curseur et la saisie du système.
- `view/` : le dessin et la souris.

## Comment ça s'utilise

```rust
let input = cx.new(|cx| TextInput::new(cx).placeholder(hint).multiline(10));
cx.subscribe(&input, |this, input, event, cx| match event {
    TextInputEvent::Changed => {}
    TextInputEvent::Submitted => {}
    TextInputEvent::Cancelled => {}
});
input.focus_handle(cx).focus(window);
```

Les touches sont déclarées à la création du premier champ. Un parent peut prendre une action avant le champ avec `capture_action` (une liste de propositions, un collage d'image).

- `TextInput::context_menu(TextMenu)` : le menu du clic droit, celui de l'application de bureau de Discord. Le champ en donne la fin (couper et copier sous une sélection, coller, coller en tant que texte simple quand le presse-papiers porte autre chose que du texte) ; l'appelant donne les libellés et les groupes d'entrées du haut (`TextMenuEntry` : case, lien, sous-menu), calculés à chaque ouverture. `Session::text_menu` les donne pour la saisie et le panneau de fil.
- `TextInput::formatting()` : la barre de mise en forme du client web de Discord (`FormatBar`) au-dessus d'une sélection faite à la souris (glisser, double ou triple clic), avec ses sept boutons : gras (`**`), italique (`*`), souligné (`__`), barré (`~~`), puis citation (`> ` en début de ligne), code (`` ` ``) et spoiler (`||`). Un bouton allumé signale la mise en forme déjà posée ; il la retire. La sélection reste la même. Les raccourcis sont Ctrl+B, Ctrl+I, Ctrl+U et Ctrl+Maj+S (`FormatText`). La zone d'écriture, la modification d'un message et le panneau de fil l'activent.
- `TextInput::masked()` : un mot de passe, chaque caractère dessiné `•` comme dans le champ du client web de Discord ; `set_masked(false, cx)` l'affiche en clair (l'œil à droite du champ). Copier et couper n'y font rien.
- `TextInput::leading(Icon)` : une icône en tête du champ, comme la loupe des champs de recherche du client web de Discord : une case de 30 px (`SEARCH_ICON_BOX`) qui porte l'icône de 16 px à la couleur du texte, 4 px de marge à gauche et 4 px avant le texte. Les sélecteurs d'émojis, de GIF et d'autocollants et le panneau des fils s'en servent avec `Icon::Search`.
