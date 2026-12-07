# gpui (modifié)

GPUI 0.2.2 de crates.io, sans ses exemples ni ses tests (ni leurs entrées dans `Cargo.toml`).

## Sommeil au repos

L'option de fenêtre `WindowOptions::idle_sleep`, coupée par défaut. Avec le focus, la fenêtre
ne dort jamais : GPUI se comporte comme sans l'option. Sans le focus, la boucle d'images
s'arrête quand rien n'attend d'être dessiné ; un changement la réveille, il est affiché, puis
elle se rendort. Wayland seulement : ailleurs l'option ne change rien.

- Ce qui tient éveillé : le focus du clavier.
- Ce qui attend : la fenêtre est à redessiner, un rappel `on_next_frame` est posé (animations
  comprises), ou une image dessinée reste à montrer.
- Ce qui réveille : les mêmes, au moment où ils arrivent, et la prise de focus (la fenêtre est
  alors à redessiner). Le réveil passe par une tâche à part, pour qu'aucun état de la
  plateforme ne soit emprunté à ce moment.
- Au réveil, la fenêtre demande une image au compositeur, qui répond quand il en veut une : une
  fenêtre cachée ne dessine rien.

## Rester ouvert sans fenêtre

`App::keep_running_without_windows`, coupée par défaut. Allumée, retirer la dernière fenêtre
n'arrête plus la boucle d'événements : l'application reste ouverte, sans rien à dessiner, et peut
rouvrir une fenêtre ; `App::quit` l'arrête toujours. Linux seulement (Wayland et X11) : ailleurs
l'option ne change rien. Sans l'appel, GPUI se comporte comme sans l'option.

Elle vit dans `src/app.rs`, `src/platform.rs` (`Platform::keep_running_without_windows`, vide par
défaut), `src/platform/linux/platform.rs` (`LinuxCommon::keep_running`) et `drop_window` de
`src/platform/linux/wayland/client.rs` et `src/platform/linux/x11/client.rs`.

## Images animées

`Img` (`src/elements/img.rs`) ne redemande plus une image à chaque image dessinée : un minuteur
réveille la vue à l'échéance de l'image suivante (au moins 10 ms), et ne tourne que si la fenêtre
a le focus. Sans le focus l'animation se fige ; la prise de focus redessine la fenêtre.

## Défilement fluide

`src/window/glide/` : toute molette passe par `Window::dispatch_event`, qui la confie à
`glide_input` avant les éléments. Les éléments (`div`, `list`, `uniform_list`, `Scroller` du kit)
ne changent pas : ils reçoivent des deltas plus petits, un par image, au lieu d'un saut.

- Molette à crans (`ScrollDelta::Lines`, Wayland `value120` et X11) : le cran n'est pas transmis,
  il s'ajoute à la distance restante, qu'un ressort critique (`spring.rs`, raideur 26 /s : 90 %
  en ~160 ms, 99 % en ~270 ms) consomme en démarrant doucement et en finissant doucement. Un
  cran de plus s'ajoute en gardant la vitesse (pas d'à-coup) ; un cran de sens contraire repart de
  zéro. Les deltas restent en lignes : chaque élément garde sa propre hauteur de ligne. Comme on
  défile par deltas et non vers une position, le contenu inséré pendant l'animation (historique)
  décale la cible tout seul ; une butée absorbe le reste.
- Pavé tactile (`ScrollDelta::Pixels`) : les deltas du doigt passent directement, sans ressort ni
  total réémis ; seule la glisse après le relâcher est ajoutée (`touch.rs`). Au relâcher
  (`TouchPhase::Ended`, envoyé par Wayland à `axis_stop`, voir `wayland/client.rs`), la vitesse est
  le déplacement des 100 dernières ms (somme à décroissance exponentielle) divisé par 100 ms : des
  événements empilés d'un coup (image lente) ne la gonflent pas, car elle ne dépasse jamais ce que
  le doigt a parcouru ; plafond 6000 px/s. La glisse décélère exponentiellement (constante 0,32 s)
  tant que la vitesse dépasse 30 px/s, et ne part que si le dernier échantillon a moins de 80 ms.
  Tout nouveau delta, cran ou geste l'arrête aussitôt (plus de glisse qui s'ajoute au doigt).
- Chaque image est demandée par `on_next_frame` seulement tant que quelque chose reste à
  défiler ; au repos plus rien ne tourne (`idle_sleep` compris). Aucune allocation par image.
- `SmoothScrolling(bool)` (global) : `false` rend les événements tels quels (saut direct). Le
  client le pose d'après « Réduire les animations » (`apply_motion`, `zones/session`).
- Le glisser de la poignée de barre n'est pas une molette : aucune animation.

## Où

- `src/platform.rs` : `WindowOptions::idle_sleep`, `PlatformWindow::sleep_when_idle` et `wake`.
- `src/window.rs` : `sleep_when_idle`, et le réveil dans `WindowInvalidator` et `on_next_frame`.
- `src/platform/linux/wayland/window.rs` : l'arrêt dans `frame`, le réveil dans `wake`, et le
  commit d'une configuration reçue pendant le sommeil.

## Pourquoi

« modifie GPUI pour avoir une option de sleep, si pas de mouvement ou de changement, se réveille
uniquement si quelque chose est à afficher », puis « ça doit être dynamique en fonction du
besoin […] si la fenêtre est focus, pas de sleep, et si on a un changement à l'écran, sortir de
sleep pour afficher le contenu puis retour au sleep » (Selixy). La batterie est une priorité.

## Liste : défilement relatif à la position courante

- Chaque événement de défilement d'une `list` s'applique à la position courante de la liste
  (`logical_scroll_top`, ou le bas pour une liste alignée en bas et collée), jamais à une position
  mesurée au dernier rendu ni à un cumul fusionné (`ScrollDelta::coalesce` remplaçait le cumul
  quand le signe changeait, y compris pour un delta nul). Un pavé tactile envoie plusieurs
  événements par image : un `scroll_to` ou une insertion d'historique entre deux rendus faisait
  repartir le calcul de l'ancienne position, donc d'un point proche du début de la liste.
- `ListState::splice` d'autant de rangées que remplacées (une rangée relue, par exemple) garde la
  hauteur mesurée de chacune et la position de la rangée du haut ; une rangée « non mesurée » a une
  hauteur nulle, et un défilement arrivé avant le rendu suivant sautait alors vers les rangées
  suivantes (recul de la position). `reset` repart toujours de rangées non mesurées.
- Banc : `GPUI_REPLAY_SCROLL=<fichier>` rejoue des événements `Pixels` (`window/replay.rs`) ; le
  fichier contient des lignes `délai_ms dy moved|ended` et est supprimé après lecture.

## Survol d'un groupe lu par un enfant

- `group_hitbox(group, cx)` (`src/elements/div.rs`) rend la zone de survol du groupe
  (`.group(…)`) en cours de dessin. Un élément personnalisé qui n'a pas la main sur son parent
  s'en sert, dans son dessin, pour savoir si la souris est dans la zone du parent
  (`HitboxId::is_hovered`), comme le fait `group_hover` pour un style.

## Glyphe transformé

- `Window::paint_glyph_transformed` (`src/window.rs`) dessine un glyphe comme `paint_glyph`,
  déplacé par une `TransformationMatrix` en pixels de l'écran, comme `paint_svg`. Le nuanceur
  appliquait déjà la matrice des sprites monochromes ; `paint_glyph` passe la matrice unité.
- Sert au gummy des styles de pseudo : chaque lettre s'étire en largeur et en hauteur autour de
  son centre sans déplacer les autres, comme un `transform: scaleX() scaleY()` du web.

## Images dans le texte

`TextSystem::set_inline_pictures` (`src/text_system/pictures/`) : un `InlinePictures` dit quels
morceaux d'un texte sont des images. Après la mise en forme de la plateforme, `apply.rs` remplace
les glyphes de chaque morceau par un seul glyphe réservé (bit de poids fort de `GlyphId`) à la
largeur de l'image et décale la suite : curseur, sélection, retour à la ligne suivent.
`LineWrapper::truncate_line` compte le morceau d'un bloc. `paint_line` dessine l'image par
`Window::paint_inline_picture` ; un dessin de glyphes fait à la main doit en faire autant
(`GlyphId::is_picture`). La mise en page reste en cache : rien ne se refait à chaque rendu.
Changer de source vide le cache. Texte à largeur forcée (`force_width`) : inchangé.

## Fondu des masques de contenu

`ContentMask` porte, en plus de ses bornes, un `ContentFade { start, end }` (`src/window.rs`) :
un masque alpha vertical, en coordonnées de fenêtre. Le contenu est opaque au-dessus de `start`,
s'efface linéairement jusqu'à `end` et reste transparent en dessous ; un fondu dont `end` n'est
pas sous `start` (le défaut, tout à zéro) ne change rien. `ContentMask::clip(bounds)` construit un
masque sans fondu ; `intersect` garde le fondu du masque intérieur, ou celui de l'extérieur si
l'intérieur n'en a pas : un `overflow_hidden` ou une liste dans le sous-arbre gardent le fondu.

- Linux (`platform/blade/shaders.wgsl`) : `fade_out` multiplie l'alpha (et la couleur en alpha
  prémultiplié) de chaque fragment des quads, ombres, soulignés, sprites mono et polychromes ;
  la rastérisation des tracés reçoit le fondu par `PathRasterizationVertex::fade`. Les surfaces
  vidéo (`SurfaceParams`) gardent leurs seules bornes.
- macOS (en-tête généré par cbindgen, `build.rs` exporte `ContentFade`) et Windows
  (`platform/windows/shaders.hlsl`, `struct ContentMask`) suivent la nouvelle disposition des
  primitives mais n'appliquent pas le fondu.
- Le coût est nul sans fondu : le fragment ne fait qu'une comparaison.

Utilisé par `faded` du kit (`crates/gpui/kit/src/layout/fade/`).

## Rendu du texte aligné sur Chromium

Le texte doit donner les mêmes pixels que le client web Discord dans Chromium sous Linux
(HarfBuzz, FreeType, Skia, niveaux de gris).

- Ligne de base (`line_baseline`, `src/text_system.rs`) : comme Blink, l'ascent et le descent sont
  arrondis au pixel physique, puis la moitié de l'interligne, arrondie vers le bas en pixels
  physiques, s'ajoute à l'ascent ; le facteur d'échelle de la fenêtre entre dans le calcul.
  `ShapedLine` (`src/text_system/line.rs`) et `TextSystem::baseline_offset` passent par elle.
- Position d'un glyphe (`Window::paint_glyph`, `src/window.rs`) : y arrondi au pixel physique le
  plus proche, x au quart de pixel le plus proche (Skia) au lieu de l'inférieur.
- Rastérisation (`src/platform/linux/freetype_glyph.rs`) : FreeType avec les réglages de Skia sous
  Linux (`FT_LOAD_TARGET_LIGHT`, sans bitmaps embarqués, niveaux de gris, décalage horizontal des
  quatre positions sous-pixel de l'atlas, boîte arrondie au pixel comme Skia). Une face FreeType
  par police, gardée tant que le système de texte vit ; les clés de l'atlas ne changent pas.
  Les emoji couleur et les polices que FreeType ne lit pas gardent swash.
- Mélange (`src/platform/blade/shaders.wgsl`, `skia_coverage`) : la table de pré-mélange de Skia
  (`SkTMaskGamma`), calculée dans le shader à partir de la luminance de la couleur du texte (3 bits),
  gamma 1,2 et contraste 0,2 par défaut ; `ZED_FONTS_GAMMA` et
  `ZED_FONTS_GRAYSCALE_ENHANCED_CONTRAST` les remplacent.
- Écart restant : sur les bords horizontaux, la couverture de FreeType du système diffère de celle
  du Chromium du banc (FreeType intégré à Chromium) ; les niveaux s'écartent de quelques unités.

### Pourquoi

« le rendu des textes doit également être pixel perfect » (Selixy).

## Curseurs de zoom

`CursorStyle::ZoomIn` et `ZoomOut` (`zoom-in`, `zoom-out` du CSS), que la visionneuse montre sur
l'image comme le client web (`wrapper__CdFCR`, `zoomed__CdFCR`). X11 et Wayland les ont ; Windows
garde sa flèche et macOS sa main.

## Troncature mesurée plusieurs fois

Un texte tronqué (`truncate`) est mesuré à plusieurs largeurs. `truncate_line` raccourcit les
plages de style qu'on lui donne : `src/elements/text.rs` lui passe une copie à chaque mesure.
Sans elle, après une mesure étroite, seuls les premiers octets du texte entier gardaient leur
police (dans la visionneuse, « Sé » en Monkey Bars et « lixy » dans la police de secours).

Les tests de ce paquet ne se lancent pas (hors de l'espace de travail) : cette correction se
vérifie à l'écran.

## Images d'émojis et vues réutilisées

Quand une image d'émoji arrive, `finish_frame` jette les mises en forme de l'image précédente, mais
garde la liste de leurs clés (`used_lines`, `used_wrapped_lines`) : une vue réutilisée y lit par
indice (`reuse_layouts`). Vider aussi ces listes faisait planter la fenêtre (« range start index
out of range »), vu au démarrage en `--preview`.

## Pas de troncature d'un texte qui tient

`truncate_line` additionne la largeur de chaque lettre, sans le crénage, alors que la boîte prend
la largeur du texte mis en forme : « L’autre » s'affichait « L’aut... » dans la visionneuse.
`src/elements/text.rs` ne tronque que si le texte entier, mis en forme, dépasse la largeur.
