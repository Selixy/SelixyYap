# menu

Le menu et ses entrées, mesurés d'après les classes de Discord.

## Qui fait quoi

- `item/` : `MenuItem`, une entrée.
- `overlay/` : `MenuOverlay`, un bloc d'entrées posé dans une fiche (la carte du compte).
- `list/` : `Menu`, la liste des entrées, des séparateurs et des titres de groupe ; `sub.rs` ouvre le sous-menu d'une entrée `children` à côté d'elle tant que le pointeur reste dessus. GPUI peint la bordure d'un élément après ses enfants : un menu qui a des sous-menus dessine donc sa bordure par un premier enfant posé sur tout son rectangle, pour que le sous-menu, peint ensuite, passe par-dessus comme sur le web où il le recouvre de 5 px. Un sous-menu ne peut pas être peint en différé (`deferred`) : son menu l'est déjà, et GPUI le refuse. Un appui sur le sous-menu ne ferme pas le menu : le menu ignore un appui qui tombe dans le rectangle de son sous-menu ouvert, et le sous-menu ne ferme rien de lui-même.

Le menu prend la largeur de sa plus longue entrée (une largeur imposée par `.w()` coupe les libellés trop longs par des points de suspension, comme le menu de l'en-tête du serveur), entre `MENU_MIN_WIDTH` et `MENU_MAX_WIDTH`, et porte l'ombre du menu de Discord (`MENU_SHADOW_*`). Le libellé d'une entrée a le texte principal, son icône le texte secondaire, comme les entrées du client web ; un séparateur est un trait de la teinte `BORDER_WASH`.

## Comment ça s'utilise

```rust
Popout::new("message-menu", position).bare().child(
    Menu::new("message")
        .item(MenuItem::new("reply", reply).icon(Icon::Reply).on_click(on_reply))
        .separator()
        .item(MenuItem::new("delete", delete).danger().on_click(on_delete))
        .on_dismiss(close),
)
```
