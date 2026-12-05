use std::time::Duration;

use gpui::{Context, Task};
use selixyyap_dialogs::MFA_WAIT;

use super::Mfa;
use crate::common::{Host, change};

const SECOND: Duration = Duration::from_secs(1);

pub(super) fn countdown(warning: bool, cx: &mut Context<'_, Host<Mfa>>) -> (u32, Option<Task<()>>) {
    if !warning {
        return (0, None);
    }
    let waiting = cx.spawn(async move |host, cx| {
        for _ in 0..MFA_WAIT {
            cx.background_executor().timer(SECOND).await;
            let counted = host.update(cx, |host, cx| {
                change(
                    host,
                    |mfa| {
                        mfa.left = mfa.left.saturating_sub(1);
                        None
                    },
                    cx,
                );
            });
            if counted.is_err() {
                return;
            }
        }
    });
    (MFA_WAIT, Some(waiting))
}
