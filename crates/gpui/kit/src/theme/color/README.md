# color

Les couleurs du thème en couleurs GPUI, et les encres du client web qui ne sont pas dans le thème.

## Qui fait quoi

- `mod.rs` : `color` (une couleur du thème en couleur GPUI), `rgb_color`, `card_block_color`.
- `text.rs` : les encres de texte. `danger_text_color`, le texte des entrées dangereuses d'un menu (sombre : `#f89797`, celui de Discord ; clair : le danger du thème) ; `positive_text_color`, le vert de « Compte actif » dans « Gérer les comptes » (sombre : `#83c096`, relevé sur le client web ; clair : le vert `live` du thème).
- `wash.rs` : `selection_color`, la couleur de surbrillance du texte choisi (celle du navigateur : sombre `#0535a4`, clair `#b4d5ff`) ; `speaker_color`, le vert du haut-parleur d'un salon vocal, celui de la présence en ligne (`selixyyap-look`, `DotInk::Live` : sombre `#45a366`, clair `#24934e`), une seule définition ; `danger_wash_color`, le fond de survol des entrées dangereuses d'un menu (sombre : `#620615` ; clair : le danger du thème à 8 %).
