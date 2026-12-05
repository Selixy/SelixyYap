use selixyyap_core::application::Action;

use crate::{Desk, Effect, Pref};

impl Desk<'_> {
    pub(in crate::pref) fn people(&mut self, pref: Pref) -> Option<Pref> {
        let prefs = &mut self.layout.prefs;
        match pref {
            Pref::BoostGems(on) => {
                prefs.boost_gems = Some(on);
                self.keep("boost_gems", on);
                self.tell(Effect::Roster);
            }
            Pref::ServerSources(on) => {
                prefs.server_sources = Some(on);
                self.keep("server_sources", on);
                self.tell(Effect::Sidebar);
            }
            Pref::SourceLogos(on) => {
                prefs.source_logos = on;
                self.keep("source_logos", on);
                self.tell(Effect::Sidebar);
            }
            Pref::ContactMain(on) => {
                prefs.contact_main = on;
                self.keep("contact_main", on);
                self.tell(Effect::Sidebar);
            }
            Pref::ShareTyping(on) => {
                prefs.share_typing = Some(on);
                self.client.share_typing = on;
                self.keep("share_typing", on);
            }
            Pref::Spellcheck(on) => {
                prefs.spellcheck = Some(on);
                self.tell(Effect::Spelling);
                self.keep("spellcheck", on);
            }
            Pref::SpellLanguage(code, on) => {
                let mut languages = prefs.spell_languages();
                languages.retain(|known| *known != code);
                if on {
                    languages.push(code);
                }
                prefs.spell_languages = Some(languages.clone());
                self.tell(Effect::Spelling);
                self.keep("spell_languages", &languages);
            }
            Pref::ReplyPing(on) => {
                prefs.reply_ping = Some(on);
                self.keep("reply_ping", on);
                self.client.dispatch(Action::ReplyPing(on));
            }
            Pref::StripTracking(on) => {
                prefs.strip_tracking = Some(on);
                self.keep("strip_tracking", on);
                self.client.dispatch(Action::StripTracking(on));
            }
            Pref::ProtectMedia(on) => {
                prefs.protect_media = Some(on);
                self.keep("protect_media", on);
                self.client.dispatch(Action::ProtectMedia(on));
            }
            Pref::HideBlocked(on) => {
                self.layout.hide_blocked = on;
                self.keep("hide_blocked", on);
                self.client.dispatch(Action::HideBlocked(on));
            }
            Pref::ShowHiddenChannels(on) => {
                prefs.show_hidden_channels = on;
                self.keep("show_hidden_channels", on);
                self.client.dispatch(Action::ShowHiddenChannels(on));
            }
            Pref::SyncReads(on) => {
                prefs.sync_discord_reads = Some(on);
                self.keep("sync_discord_reads", on);
                self.client.dispatch(Action::SyncDiscordReads(on));
            }
            other => return Some(other),
        }
        None
    }
}
