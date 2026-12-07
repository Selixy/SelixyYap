# words

La complétion pendant la frappe : l'hôte des plugins qui la proposent et l'état de la bulle,
sans interface. La fenêtre la dessine dans `crates/gpui/zones/words`. La crate ne connaît
aucun plugin : elle répond à des capacités (`words`, `learn`).
