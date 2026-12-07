# card

- `view.rs` : la carte ; la cliquer ouvre le salon dans le navigateur.
- `head.rs` : le titre en `ABC Ginto Discord Nord` (police posée par `scripts/fetch-logos`) et les deux prix.
- `perks.rs` : les avantages de chaque formule.
- `art.rs` : les nuages et Wumpus de la carte Nitro, récupérés par `scripts/fetch-logos`.
- `glow.rs` : le fond rose vers bleu (`container_pmhtZL::before`) et la pastille « essai gratuit activé »
  (`pill_-PybZ8`), que le web montre pendant un essai Nitro (`trial_id`, `trial_ends_at` de l'abonnement).

Le masque radial du web n'existe pas dans GPUI : un second dégradé vertical vers le fond de la carte l'approche.
