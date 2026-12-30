use gpui::{App, AppContext, Application};
use selixyyap_desktop_update::build_info::BuildInfo;
use selixyyap_gpui_dialogs::install_prompts;
use selixyyap_gpui_kit::{Assets, install_fonts, set_emoji_sources, set_fetched};
use selixyyap_gpui_session::{Session, apply_preferences, flush_all};

use super::{create::create, raise::listen};
use crate::{
    link::Launched,
    system::{Start, install},
};

pub fn run(launched: Launched, build: BuildInfo<'static>) {
    let Launched {
        client,
        mut instance,
        background,
        link,
    } = launched;
    let launches = instance.as_mut().map(listen);
    let preview = client.state().preview;
    let fetched = client.root().join("logos");
    Application::new()
        .with_assets(Assets::over(fetched.clone()))
        .run(move |cx: &mut App| {
            apply_preferences(cx, client.root());
            install_fonts(cx, &client.root().join("fonts"));
            install_prompts(cx);
            set_fetched(cx, fetched);
            set_emoji_sources(Vec::new(), cx);
            let session = cx.new(|cx| Session::new(client, cx));
            Session::show_custom_emojis(&session, cx);
            if preview {
                create(&session, cx).expect("the window opens");
                cx.activate(true);
            } else {
                let start = Start {
                    build,
                    background,
                    link,
                    launches,
                };
                install(session, start, cx);
            }
        });
    flush_all();
    drop(instance);
}
