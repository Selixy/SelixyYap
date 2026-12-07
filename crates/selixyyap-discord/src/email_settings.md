# email_settings.rs

La section « E-mail » de Notifications : `GET` et `PATCH /users/@me/email-settings`, comme le client web
(`{"settings": {"categories": {…}}}`, une réponse avec toutes les catégories). `CATEGORIES` donne les cinq
que le web montre, dans son ordre ; « Se désabonner » les met toutes à faux. La route a été lue dans le
paquet du client web (docs.discord.food non consulté).
