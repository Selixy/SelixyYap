# scroll

`Scroller` : un défilement vertical et sa barre. `ScrollbarOverlay` : la barre seule, posée sur
une zone qui défile déjà (`gpui::list`, `uniform_list`, `div` suivi par un `ScrollHandle`).

Les barres reprennent les classes du client Discord (`scroller*`) :

- `Scrollbar::Thin` (`thin`) : 8 px, poignée de 4 px (bord transparent de 2 px), toujours visible.
- `Scrollbar::ThinFade` (`thin` + `fade`) : la même, visible seulement quand la souris est sur la
  zone ou pendant un glisser.
- `Scrollbar::Auto` (`auto`) : 16 px, poignée de 8 px (bord de 4 px), piste transparente.
- `Scrollbar::AutoThemed` (`auto` + `customTheme`) : la même, mais sa poignée n'apparaît que
  lorsque la souris est sur la zone ou pendant un glisser (`:not(:hover)` sur le défilement des
  messages) ; sa piste reste visible : sous un thème client, elle fait 8 px, arrondie, prend
  `--background-mod-muted` (`MUTED_WASH`), sur toute la hauteur.
- `Scrollbar::AutoFade` (`auto` + `fade`) : `Auto`, visible seulement quand la souris est sur la
  zone ou pendant un glisser ; la liste des votants d'un sondage (`voters_S9aZ6q`).
- `Scrollbar::None` : pas de barre.

La poignée mesure au moins 40 px bord compris, ses bouts sont ronds ; sa couleur est celle du
thème (`scrollbar_thin`, `scrollbar_auto`, les `--scrollbar-*-thumb` de Discord). La poignée se
glisse ; un clic dans la piste avance d'une page vers lui.

## Quelle barre où (relevé sur le client web)

- `AutoThemed` : les messages.
- `Auto` : la page des réglages (utilisateur et serveur), les listes de ces pages (bannis, journal,
  invitations, membres, rôles, emoji), la liste des amis, les fils et les forums.
- `ThinFade` : la navigation des réglages, le rail, les salons, les membres, les GIF, les panneaux
  d'appel (appareils, partage d'écran, soundboard) et la scène d'appel.
- `Thin` : les grilles d'émojis et d'autocollants, les modales.
- `None` : la colonne des sections du sélecteur.

## Qui fait quoi

- `builder.rs` : `Scroller`, `Scrollbar` et leurs réglages. La position est gardée tant que
  l'identifiant est dessiné ; `track` la confie à un `ScrollHandle` extérieur. Les méthodes de
  style s'appliquent à la zone qui défile.
- `view.rs` : la zone qui défile, avec sa barre.
- `overlay.rs` : `ScrollbarOverlay`, la barre posée sur une zone (sa poignée tenue et son survol
  gardés par identifiant) ; `on(contenu)` l'enveloppe avec la zone, dans un cadre qui prend la
  place restante de la colonne.
- `bar/` : la barre. `source.rs` : `ScrollSource`, ce qui défile (un `ScrollHandle` ou une
  `ListState`, qui fige la hauteur des rangées pendant un glisser) ; `from.rs` : les conversions ;
  `geometry.rs` : la piste et la poignée ; `paint.rs` : le dessin, le survol, le clic et le
  glisser.

## Défilement fluide

La molette et le pavé tactile glissent sans rien faire ici : le mécanisme est dans GPUI embarqué
(`vendor/gpui`, section « Défilement fluide »), il alimente `Scroller`, `list` et `uniform_list`
avec des deltas par image. La poignée de barre se glisse sans animation. « Réduire les
animations » coupe la glisse.
