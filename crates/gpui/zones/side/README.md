# selixyyap-gpui-side

Les panneaux à droite de la conversation, les fils, les forums et les superpositions.

## Qui fait quoi

- `src/people/` : `Members`, la liste des membres du salon, et le dessin d'un profil.
- `src/found/` : `Pinned`, les messages épinglés, et `Results`, les résultats d'une recherche.
- `src/threads/` : `ThreadPanel`, le fil à côté ; `Threads`, la liste des fils ; `Forum`, les
  posts d'un salon forum.
- `src/overlay/` : `PersonCard`, la carte d'une personne ; `Viewer`, la visionneuse ; la prise
  du clavier et la place des popouts.

## Comment ça s'utilise

```rust
cx.new(|cx| Members::new(session, window, cx))
cx.new(|cx| Results::new(session, window, cx))
cx.new(|cx| ThreadPanel::new(session, window, cx))
cx.new(|cx| Forum::new(session, window, cx))
cx.new(|cx| Pinned::new(session, window, cx))
cx.new(|cx| Threads::new(session, window, cx))
cx.new(|cx| PersonCard::new(session, window, cx))
cx.new(|cx| Viewer::new(session, window, cx))
```

`Members` choisit lui-même la liste, le profil ou rien (fil ouvert, recherche), et fixe sa
largeur. `Members::set_hidden` masque la liste. `Results` et `ThreadPanel` prennent la droite
tant que le cœur montre une recherche ou un fil. `Forum` prend la place des messages d'un salon
forum. `Pinned`, `Threads`, `PersonCard` et `Viewer` ne prennent aucune place et se posent en
derniers enfants de la racine de la fenêtre, dans cet ordre ; `Pinned::set_place` et
`Threads::set_place` disent ce qui est au-dessus de l'en-tête et donnent le coin que retient leur
bouton de l'en-tête (`HeaderAnchors` de la conversation), où le popout s'aligne à l'ouverture.
