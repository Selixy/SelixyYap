// Un battement d'une seconde, à la cadence du texte vivant, tant que la liste le garde en vie.

use std::time::Duration;

use gpui::{Context, Task};
use selixyyap_core::{application::InvitesPage, clock};

const BEAT: Duration = Duration::from_secs(1);

pub(super) struct Tick {
    _beat: Task<()>,
}

impl Tick {
    pub fn new(cx: &Context<'_, Self>) -> Self {
        let beat = cx.spawn(async move |tick, cx| {
            loop {
                cx.background_executor().timer(BEAT).await;
                if tick.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        });
        Self { _beat: beat }
    }
}

pub(super) fn counting(page: &InvitesPage) -> bool {
    let now = clock::now_ms() / 1000;
    page.invites
        .iter()
        .any(|invite| invite.expires.is_some_and(|expires| expires > now))
}
