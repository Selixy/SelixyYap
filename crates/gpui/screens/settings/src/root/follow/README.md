# follow

Ce que l'écran des réglages suit.

- `state.rs` : l'état de la session. `follow` ouvre ou quitte « Modifier les profils » selon `profile_editor` (fermer l'éditeur ramène à la page Compte) ; `follow_asked_page` ouvre la page qu'un autre écran demande (`user_settings_page`) puis consomme la demande ; `sync_section` ouvre ou ferme l'éditeur selon la section, et demande le nombre d'appareils connectés et le statut du compte pour la page Compte.
- `scroll.rs` : le défilement. La navigation suit la section choisie ; `current_sub` est la sous-section que le défilement de la page a atteinte (plus bas de `lift` sous un élément collant).
