# selixyyap-gpui-call

L'appel vocal dans la fenêtre GPUI.

## Qui fait quoi

- `src/common/` : le partagé (envoi au cœur, préférences, boutons, curseur).
- `src/video/` : les images des caméras et des partages.
- `src/panels/` : le panneau « Voix connectée » et les fenêtres flottantes.
- `src/screen/` : la vue d'appel, l'appel entrant, le changement de salon.

## Comment ça s'utilise

- `CallStage::new(session, window, cx)` : la vue d'appel, au-dessus de la conversation. Elle prend
  toute la place d'un salon vocal (`covers_conversation(state)`), une bande pour un appel privé, et
  rien sinon.
- `CallOverlay::new(session, window, cx)` : l'appel entrant, la sonnerie, le changement de salon et
  le micro à l'arrivée.
- `VoiceDock::new(session, window, cx)` et `dock_height(state)` : le panneau « Voix connectée ».
- `PopupHost`, `toggle_panel`, `popup_layer` : les fenêtres `Panel` ouvertes depuis une vue.
- `call_buttons(session, cx)` : les boutons d'appel d'un en-tête de conversation privée.
- `shown_audio`, `toggle_audio`, `observe_prefs` : le micro et le casque du panneau du compte.

Sans appel, rien ne tourne : pas de minuterie, pas de décodage.
