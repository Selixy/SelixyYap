# safety

La page « Configuration de la sécurité ».

## Qui fait quoi

- `page.rs` : `safety_page`, le niveau de vérification, l'exigence de 2FA et les filtres de contenu, séparés par des traits ; la dernière phrase de la note de vérification est en gras hors serveur de communauté.
- `scale.rs` : une échelle de choix (niveaux ou filtres) : une carte affiche la valeur courante et « Modifier », qui déplie les options dans la carte ; les options non offertes sont grisées. `SafetyScale` retient quelle carte est dépliée (`Local::scale`).
- `mfa.rs` : l'interrupteur de 2FA pour les actions de modération et sa note.
