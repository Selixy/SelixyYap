# sign_in

Se connecter par e-mail ou téléphone et mot de passe, comme la page de connexion du client web de Discord (https://docs.discord.food/authentication).

## Qui fait quoi

- `request.rs` : `Credentials`, le corps de `POST /auth/login` (`login`, `password`, `undelete`, `login_source`, `gift_code_sku_id`) ; `MfaMethod`, la route et le corps de la double authentification (`/auth/mfa/totp`, `/auth/mfa/sms`, `/auth/mfa/backup`).
- `answer.rs` : `Answer::read`, ce que Discord répond, lu sans réseau.
- `send.rs` : `password`, `confirm` et `send_sms`, les requêtes.
- `tests.rs` : les réponses de Discord, simulées.

## Comment

Discord répond par un jeton (`Answer::Token`), par un ticket de double authentification avec les méthodes du compte (`Answer::Mfa`), par un captcha hCaptcha (`Answer::Captcha`, résolu par `crate::captcha` puis renvoyé avec la solution), par une nouvelle connexion à confirmer depuis l'e-mail (`Answer::NewLocation`), par un compte désactivé ou en cours de suppression (`Answer::Disabled`, qu'on renvoie avec `undelete` pour le rouvrir), ou par des erreurs de champ (`Answer::Fields`, chacune sous son champ, `login` ou `password` ou `code`).

Le `Debug` de `Credentials`, de `Mfa` et d'`Answer` laisse de côté le mot de passe, le ticket et le jeton, pour qu'aucun journal ni panique ne les montre.

Le code saisi perd ses espaces et ses tirets, comme les codes de secours affichés par Discord. Les clés de sécurité (`webauthn`) se signalent sans se faire : elles demandent un navigateur.
