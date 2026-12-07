# invites

La page « Invitations » : les invitations du serveur, décomptées en direct, et le dialogue des actions de sécurité.

## Qui fait quoi

- `page.rs` : `invites_page`, le titre et son texte en 16 px, les actions (pause ou reprise des invitations, création d'un lien si la permission le permet), les titres de colonnes en 16 px semi-moyen sans coupure de « Utilisations », et la liste virtuelle (`uniform_list`, seules les lignes visibles sont construites, relues dans la session à chaque dessin).
- `row.rs` : une ligne de 62 px séparée de la suivante par un trait (nom d'affichage de l'invitant et salon, code, utilisations et compte à rebours en chasse fixe `code_family`, rôles) ; le bouton rond de révocation (`circle-x`) apparaît au survol ; les lignes s'estompent quand les invitations sont en pause.
- `security.rs` : `security_dialog`, le dialogue « Actions de sécurité » (durée, pause des invitations, pause des messages privés, enregistrer) ; `Échap` le ferme par `server_cancel`.
- `tick.rs` : `Tick`, un battement d'une seconde (la cadence du texte vivant), gardé en vie par la liste tant que la page est affichée et qu'une invitation a une échéance à venir.

## Comment

Les actions sont celles du cœur : `Action::Invites` avec `InviteInput::{Revoke, Create, Security, Hours, PauseInvites, PauseDms, SaveSecurity, CloseSecurity}`. Les colonnes, durées de pause et comptes à rebours viennent de `selixyyap_server_settings`, comme le cœur les donne.
