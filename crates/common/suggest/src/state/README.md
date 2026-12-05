# state

- `dispatcher.rs` : `Dispatcher`, ce qui lit l'application et lui envoie une action ; le
  `Client` l'est, chaque fenêtre peut l'être.
- `suggestions.rs` : `Suggestions` ; `step` fait tourner la ligne allumée, `clear` ferme tout.
- `mentions.rs` : `sync_mentions` ne recalcule les mentions que si leur source a changé.
