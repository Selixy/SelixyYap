# form

La colonne de gauche de la page de connexion de Discord, selon l'étape.

## Qui fait quoi

- `mod.rs` : `form`, la colonne de l'étape en cours.
- `field.rs` : `Field`, un champ comme ceux de Discord : libellé et astérisque rouge, boîte de 8 px d'arrondi, l'erreur en rouge dessous (« Ce champ est obligatoire » pour un champ vide).
- `password.rs` : e-mail ou téléphone, mot de passe (l'œil l'affiche ou le masque), « Tu as oublié ton mot de passe ? », « Connexion », « Besoin d'un compte ? S'inscrire », et « Retour » quand on ajoute un compte. Quand des comptes sont enregistrés, un bouton secondaire « Retour » (petit chevron gauche) au-dessus du titre revient à « Choisir un compte ».
- `mfa.rs` : la double authentification : le code de la méthode choisie, les autres méthodes du compte en liens, « Retour ».
- `notices.rs` : le captcha ouvert dans le navigateur et le compte désactivé ou en suppression, avec « Restaurer le compte ».

## Comment

Les textes sont ceux du client web de Discord, en français et en anglais ; les erreurs sous les champs sont celles que Discord renvoie. « Tu as oublié ton mot de passe ? » et la clé d'accès ouvrent discord.com/login dans le navigateur : la page ne les fait pas elle-même.
