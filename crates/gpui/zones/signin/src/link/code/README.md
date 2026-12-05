# code

Le code QR que l'application Discord du téléphone scanne, comme sur la page de connexion de Discord.

## Qui fait quoi

- `panel.rs` : `square`, le carré blanc de 176 px, le code de 160 px dedans et le logo de Discord rond au centre ; vide tant que le code n'est pas là.
- `qr.rs` : `Qr`, les modules du code et leur dessin, noir sur blanc, à l'échelle du carré.
