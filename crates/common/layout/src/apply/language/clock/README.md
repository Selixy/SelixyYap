# clock

## Qui fait quoi

- `prefs.rs` : l'horloge que donnent les réglages (`settle_clock`, `apply_clock`, `hour_cycle_code`, `set_hour_cycle`, `clock`). En automatique, elle est sur 12 heures là où le mois s'écrit en premier.
- `sent.rs` : `Clock::sent`, l'heure d'envoi d'un message comme la fenêtre l'écrit, et l'attente jusqu'à la minute ou au jour suivant.
