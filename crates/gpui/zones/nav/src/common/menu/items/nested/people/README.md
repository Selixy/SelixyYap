# people

Les sous-menus qui parlent d'une personne.

- `invite.rs` : `invitable`, les serveurs où inviter la personne d'un MP.
- `roles.rs` : `roles`, les rôles d'un membre, cochés s'il les a, grisés si on ne peut pas les
  donner ; `role_count` compte les entrées montrées (« Rôle » ou « Rôles »). Sans la permission
  de gérer les rôles, ce sont les rôles du membre, en entrées simples sans case ni action, comme
  le client web (module `733502a1b0cc89ed` : `MenuItem` sans `action` hors de `canManageRoles`).
- `dot.rs` : `role_dot`, le rond de la couleur du rôle devant son nom.

## Pourquoi

Le client web met devant chaque rôle, cochable ou non, un `leadingAccessory` de type `roleDot`.
Avec le style de rôle par défaut (pas « dot »), c'est un rond (`roleCircle` : 12 px, coins
arrondis à 50 %) centré dans une boîte de 20 px (`roleDotAccessory`), à 8 px du libellé. Un rôle
sans couleur prend la couleur par défaut de Discord, `#99aab5` (`DEFAULT_ROLE_COLOR`, par
`role_colour`). Les dégradés des rôles à plusieurs couleurs ne sont pas faits : le cœur ne garde
qu'une couleur par rôle.
