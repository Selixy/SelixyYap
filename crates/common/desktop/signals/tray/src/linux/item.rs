use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use ksni::{MenuItem, menu::StandardItem};
use selixyyap_core::i18n::tr;

use super::run::choose;
use crate::{Choice, Chosen, Shown};

pub(super) struct Item {
    pub(super) shown: Shown,
    pub(super) icons: [Vec<ksni::Icon>; 2],
    pub(super) chosen: Chosen,
    pub(super) online: Arc<AtomicBool>,
}

impl ksni::Tray for Item {
    fn id(&self) -> String {
        "selixyyap".into()
    }

    fn title(&self) -> String {
        "SelixyYap".into()
    }

    fn category(&self) -> ksni::Category {
        ksni::Category::Communications
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        self.icons[usize::from(self.shown.unread)].clone()
    }

    fn tool_tip(&self) -> ksni::ToolTip {
        ksni::ToolTip {
            title: "SelixyYap".into(),
            description: if self.shown.unread {
                tr("Unread messages").into()
            } else {
                String::new()
            },
            ..Default::default()
        }
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        choose(&self.chosen, Choice::Open);
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        let item = |label: &str, choice| {
            StandardItem {
                label: label.into(),
                activate: Box::new(move |item: &mut Self| choose(&item.chosen, choice)),
                ..Default::default()
            }
            .into()
        };
        let mut menu = vec![item(tr("Open SelixyYap"), Choice::Open)];
        if self.shown.call {
            menu.push(item(tr("Disconnect"), Choice::Disconnect));
        }
        menu.push(MenuItem::Separator);
        menu.push(item(tr("Quit"), Choice::Quit));
        menu
    }

    fn watcher_online(&self) {
        tracing::info!("tray icon shown");
        self.online.store(true, Ordering::Relaxed);
        choose(&self.chosen, Choice::Available);
    }

    fn watcher_offline(&self, reason: ksni::OfflineReason) -> bool {
        tracing::info!(?reason, "no tray to show the icon");
        self.online.store(false, Ordering::Relaxed);
        choose(&self.chosen, Choice::Available);
        true
    }
}
