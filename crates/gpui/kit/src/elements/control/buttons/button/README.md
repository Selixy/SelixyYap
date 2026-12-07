# button

`Button` : un libellé, une icône optionnelle avant (`icon`) ou après (`trailing_icon`, décalée de 8 px du libellé), un émoji en image avant le libellé (`emoji`, que l'appelant dessine) ; désactivé, il ne répond plus.

## Qui fait quoi

- `builder.rs` : le bouton et ses réglages.
- `view.rs` : le clic et le dessin.

## Comment ça s'utilise

```rust
Button::new("delete", label)
    .kind(ButtonKind::Danger)
    .size(ButtonSize::Sm)
    .on_click(cx.listener(Self::delete))
```
