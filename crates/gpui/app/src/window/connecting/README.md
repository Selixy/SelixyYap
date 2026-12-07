# connecting

L'écran de connexion du client web de Discord : il couvre toute la fenêtre, barre de titre comprise,
tant que la session de la passerelle n'est pas établie.

## Qui fait quoi

- `view.rs` : `Connecting`, la vue. Elle suit `AppState::discord_connecting` (hors aperçu) : à
  l'apparition elle tire une astuce, décode l'animation et lance la minuterie de 10 s qui fait monter
  la barre des problèmes ; au départ elle s'efface en 200 ms, puis rend l'image (mémoire et atlas).
  La première apparition, au démarrage, ne s'anime pas.
- `spinner.rs` : l'animation (`crates/common/assets/animations/connecting.webp`) décodée en
  `RenderImage`, et son élément de 200 × 200.
- `tip.rs` : les astuces simples du client web (clés `connecting.tip.*`), le tirage, et le bloc
  « Le savais-tu » remonté de 20 px.
- `problems.rs` : la barre « Problèmes de connexion ? Dis-le nous ! » et ses deux liens (« Tweete-nous »
  vers twitter.com/discord_support, « État du réseau » vers discordstatus.com), qui glisse du bas en
  200 ms.

## Comment

Les mesures viennent de la classe `container_oDjP9R` du client web et de ses enfants
(`metrics::CONNECTING_*`). Le comportement est décrit dans `docs/client/window.md`.

## Pourquoi

Hors connexion, Discord montre cet écran au lieu de laisser la fenêtre figée.
