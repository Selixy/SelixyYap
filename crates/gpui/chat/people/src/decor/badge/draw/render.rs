use gpui::{
    App, InteractiveElement, IntoElement, ParentElement, RenderOnce, StatefulInteractiveElement,
    Styled, Window, div, img, px,
};
use selixyyap_core::i18n::tr;
use selixyyap_gpui_kit::{Glyph, Icon, Tooltip, color, metrics, theme};

use super::tag::{label_tag, server_tag};
use crate::{Badge, BadgeKind};

const ICON: f32 = 14.0;

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let colors = theme(cx);
        let badge = div().flex().flex_none().items_center();
        let mark = |icon, tint| Glyph::new(icon).size(ICON).color(color(tint));
        match self.kind {
            BadgeKind::Bot => badge.child(label_tag(tr("looks.app"), None, colors)),
            BadgeKind::VerifiedApp => badge.child(label_tag(
                tr("looks.app"),
                Some(Icon::VerifiedCheck),
                colors,
            )),
            BadgeKind::OriginalPoster => badge.child(label_tag(tr("message.op"), None, colors)),
            BadgeKind::Official => badge.child(label_tag(
                tr("sidebar.dms.official"),
                Some(Icon::VerifiedCheck),
                colors,
            )),
            BadgeKind::Tag(tag) => badge.child(server_tag(&tag, &self.ctx, colors)),
            BadgeKind::RoleIcon(url) => badge.size(px(metrics::ICON_SMALL)).children(
                self.ctx
                    .pictures
                    .get(&url)
                    .map(|picture| img(picture).size(px(metrics::ICON_SMALL))),
            ),
            BadgeKind::NewMember => badge.child(mark(Icon::StarFilled, colors.live)),
            BadgeKind::Owner => badge.child(mark(Icon::Crown, colors.loud)),
            BadgeKind::Boosting(since) => badge.child(
                div()
                    .id(since.clone())
                    .child(mark(Icon::Gem, colors.accent))
                    .tooltip(Tooltip::text(since)),
            ),
            BadgeKind::TimedOut => badge.child(mark(Icon::Clock, colors.danger)),
        }
    }
}
