# invites

La page « Invitations » : les invitations du serveur, décomptées en direct, et le dialogue des actions de sécurité.

## Qui fait quoi

- `page.rs` : `invites_page`, le titre, les actions (pause ou reprise des invitations, création d'un lien si la permission le permet), les titres de colonnes et la liste virtuelle (`uniform_list`, seules les lignes visibles sont construites, relues dans la session à chaque dessin).
- `row.rs` : une ligne (invitant et salon, code, utilisations, compte à rebours, rôles) ; le bouton de révocation apparaît au survol ; les lignes s'estompent quand les invitations sont en pause.
- `security.rs` : `security_dialog`, le dialogue « Actions de sécurité » (durée, pause des invitations, pause des messages privés, enregistrer) ; `Échap` le ferme par `server_cancel`.
- `tick.rs` : `Tick`, un battement d'une seconde (la cadence du texte vivant), gardé en vie par la liste tant que la page est affichée et qu'une invitation a une échéance à venir.

## Comment

Les actions sont celles du cœur : `Action::Invites` avec `InviteInput::{Revoke, Create, Security, Hours, PauseInvites, PauseDms, SaveSecurity, CloseSecurity}`. Les colonnes, durées de pause et comptes à rebours viennent de `selixyyap_server_settings`, comme le cœur les donne.
