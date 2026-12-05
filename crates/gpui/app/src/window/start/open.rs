use gpui::{App, AppContext, Application};
use selixyyap_chat::people::set_logos;
use selixyyap_gpui_kit::{Assets, install_fonts};
use selixyyap_gpui_session::{Session, apply_preferences, flush_all};

use super::{create::create, raise::listen};
use crate::{
    link::Launched,
    system::{Start, install},
};

pub fn run(launched: Launched) {
    let Launched {
        client,
        mut instance,
        background,
        link,
    } = launched;
    let launches = instance.as_mut().map(listen);
    let preview = client.state().preview;
    Application::new()
        .with_assets(Assets)
        .run(move |cx: &mut App| {
            apply_preferences(cx, client.root());
            install_fonts(cx, &client.root().join("fonts"));
            set_logos(cx, client.root().join("logos"));
            let session = cx.new(|cx| Session::new(client, cx));
            if preview {
                create(&session, cx).expect("the window opens");
                cx.activate(true);
            } else {
                let start = Start {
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
