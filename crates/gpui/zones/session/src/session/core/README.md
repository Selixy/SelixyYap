# core

- `session.rs` : `Session`, son état, `app` et les actions.
- `rules/` : les règles du kit posées depuis la session (émojis, animations).
- `shared.rs` : `SharedWords`, les processus des plugins partagés par les champs.
- `words.rs` : les offres que les bulles
  observent, leur mise à jour quand la page change un plugin, et l'apprentissage : chaque
  message envoyé depuis la saisie ou un fil (ni une commande, ni une modification), sur un
  fil d'arrière-plan, seulement si un plugin offre `learn`.
