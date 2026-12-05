# menu

Le menu et ses entrées, mesurés d'après les classes de Discord.

## Qui fait quoi

- `item/` : `MenuItem`, une entrée.
- `overlay/` : `MenuOverlay`, un bloc d'entrées posé dans une fiche (la carte du compte).
- `list/` : `Menu`, la liste des entrées, des séparateurs et des titres de groupe ; `sub.rs` ouvre le sous-menu d'une entrée `children` à côté d'elle tant que le pointeur reste dessus.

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
