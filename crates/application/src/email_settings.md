# email_settings.rs

`Action::SetEmails` : la catégorie change tout de suite à l'écran et la demande part. Si Discord refuse, le
service relit les réglages (`protocol/discord/src/discord_text/emails.rs`) et l'écran revient à leur état.
Sans compte, ou en aperçu, rien ne part.
