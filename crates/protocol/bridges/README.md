# bridges

- Qui : les autres messageries (WhatsApp, Messenger, Instagram, LinkedIn), portées par le processus `selixyyap-sidecar`, lancé une fois une messagerie liée et à qui on parle en lignes JSON sur stdin et stdout. Voir docs/bridges.md.
- Comment : `selixyyap-core` la réexporte sous `selixyyap_core::bridges`. La feature `bridges` active l'acteur et le sidecar ; sans elle, seuls les types restent.
