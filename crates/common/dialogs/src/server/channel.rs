use selixyyap_core::{
    application::{ChannelAsk, ChannelDialog},
    chat::ChannelKind,
    i18n::{self, tr},
};

pub struct ChannelWords {
    pub title: String,
    pub detail: String,
    pub confirm: String,
    pub deleting: bool,
    pub choosing_kind: bool,
    pub field: Option<(&'static str, &'static str)>,
}

pub fn channel_words(asked: &ChannelDialog) -> ChannelWords {
    let category = asked.kind == ChannelKind::Category;
    let (title, detail, confirm) = channel_titles(asked, category);
    let deleting = matches!(asked.ask, ChannelAsk::Delete(_));
    let field = if category {
        (
            tr("common.category_name"),
            tr("server_dialogs.new_category"),
        )
    } else {
        (tr("common.channel_name"), tr("server_dialogs.new_channel"))
    };
    ChannelWords {
        title,
        detail,
        confirm,
        deleting,
        choosing_kind: matches!(asked.ask, ChannelAsk::Create { .. }) && !category,
        field: (!deleting).then_some(field),
    }
}

fn channel_titles(asked: &ChannelDialog, category: bool) -> (String, String, String) {
    let thing = if category {
        tr("server_dialogs.category")
    } else {
        tr("server_dialogs.channel")
    };
    let named = if asked.kind == ChannelKind::Text {
        format!("#{}", asked.name)
    } else {
        asked.name.clone()
    };
    match &asked.ask {
        ChannelAsk::Create { .. } => {
            let within = if asked.name.is_empty() {
                &asked.server_name
            } else {
                &asked.name
            };
            let create = tr(if category {
                "server_dialogs.create_category"
            } else {
                "server_dialogs.create_channel"
            })
            .to_owned();
            let detail = if category {
                String::new()
            } else {
                i18n::fill(tr("server_dialogs.in"), &[within])
            };
            (create.clone(), detail, create)
        }
        ChannelAsk::Duplicate(_) => (
            tr("common.duplicate_channel").to_owned(),
            i18n::fill(
                tr("server_dialogs.a_copy_of_with_its_settings_and_permissi"),
                &[&named],
            ),
            tr("common.create_channel").to_owned(),
        ),
        ChannelAsk::Delete(_) => {
            let delete = i18n::fill(tr("server_dialogs.delete"), &[&thing]);
            (
                delete.clone(),
                i18n::fill(
                    tr("server_dialogs.are_you_sure_you_want_to_delete_this_can"),
                    &[&named],
                ),
                delete,
            )
        }
    }
}
