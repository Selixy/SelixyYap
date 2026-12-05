use std::sync::Arc;

use selixyyap_chat::text::markdown_body;
use selixyyap_core::application::ProfileView;
use selixyyap_markdown::Body;

use super::cosmetic::Run;

#[derive(Default)]
pub struct ProfilePanel {
    parsed: Option<(Arc<ProfileView>, Arc<Body>)>,
    pub(super) run: Option<Run>,
}

impl ProfilePanel {
    pub(crate) fn bio(&mut self, view: &Arc<ProfileView>) -> Option<Arc<Body>> {
        if view.profile.bio.trim().is_empty() {
            return None;
        }
        if let Some((from, body)) = &self.parsed
            && Arc::ptr_eq(from, view)
        {
            return Some(Arc::clone(body));
        }
        let profile = &view.profile;
        let body = Arc::new(markdown_body(&profile.bio, &profile.bio_emoji));
        self.parsed = Some((Arc::clone(view), Arc::clone(&body)));
        Some(body)
    }
}
