# levels

Les réglages de niveau du micro, dans la section Voix.

## Qui fait quoi

- `sensitivity.rs` : le curseur Sensibilité de la détection de la voix, de -100 dB à 0 dB comme le curseur du client web (valeur moins 100), sous le profil d'entrée ; la conversion est celle de `selixyyap_settings` (`set_sensitivity`, `sensitivity_value`).
- `tuning.rs` : contrôle automatique de gain.
