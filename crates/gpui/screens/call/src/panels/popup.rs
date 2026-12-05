use gpui::{
    AnyElement, AnyView, AppContext, Context, Corner, DismissEvent, Entity, EventEmitter,
    IntoElement, ParentElement, Pixels, Point, Render, Subscription, Window, px,
};
use selixyyap_gpui_kit::Popout;
use selixyyap_gpui_session::Session;

use super::{DeviceMenu, PersonMenu, SharePicker, SoundBoard};

const SAME_CLICK: f32 = 4.0;

#[derive(Clone, Debug, PartialEq)]
pub enum Panel {
    Devices { input: bool },
    Share,
    Soundboard,
    Person { room: String, user: String },
}

struct Open {
    panel: Panel,
    view: AnyView,
    at: Point<Pixels>,
    _closes: Option<Subscription>,
}

#[derive(Default)]
pub struct Popups {
    open: Option<Open>,
    closed: Option<(Panel, Point<Pixels>)>,
}

pub trait PopupHost: Sized + 'static {
    fn popups(&mut self) -> &mut Popups;
}

fn mount<H: PopupHost, V: Render + EventEmitter<DismissEvent>>(
    view: Entity<V>,
    cx: &mut Context<'_, H>,
) -> (AnyView, Option<Subscription>) {
    let closes = cx.subscribe(&view, |host, _, _: &DismissEvent, cx| {
        host.popups().open = None;
        cx.notify();
    });
    (view.into(), Some(closes))
}

pub fn toggle_panel<H: PopupHost>(
    host: &mut H,
    session: &Entity<Session>,
    (panel, at): (Panel, Point<Pixels>),
    window: &mut Window,
    cx: &mut Context<'_, H>,
) {
    let popups = host.popups();
    let dismissed = popups.closed.take().is_some_and(|(closed, from)| {
        let by = at - from;
        closed == panel && by.x.abs() < px(SAME_CLICK) && by.y.abs() < px(SAME_CLICK)
    });
    let shown = popups.open.take().is_some_and(|open| open.panel == panel);
    cx.notify();
    if dismissed || shown {
        return;
    }
    let session = session.clone();
    let (view, closes) = match &panel {
        Panel::Devices { input } => {
            let input = *input;
            mount(cx.new(|cx| DeviceMenu::new(session, input, cx)), cx)
        }
        Panel::Share => mount(cx.new(|cx| SharePicker::new(session, window, cx)), cx),
        Panel::Soundboard => mount(cx.new(|cx| SoundBoard::new(session, cx)), cx),
        Panel::Person { room, user } => {
            let place = (room.clone(), user.clone());
            mount(cx.new(|cx| PersonMenu::new(session, place, cx)), cx)
        }
    };
    host.popups().open = Some(Open {
        panel,
        view,
        at,
        _closes: closes,
    });
}

pub fn popup_layer<H: PopupHost>(host: &mut H, cx: &mut Context<'_, H>) -> Option<AnyElement> {
    let open = host.popups().open.as_ref()?;
    let corner = match open.panel {
        Panel::Person { .. } => Corner::TopLeft,
        _ => Corner::BottomLeft,
    };
    let view = cx.entity();
    let popout = Popout::new("call-popup", open.at)
        .anchor(corner)
        .bare()
        .child(open.view.clone())
        .on_dismiss(move |window, cx| {
            let at = window.mouse_position();
            view.update(cx, |host, cx| {
                let popups = host.popups();
                popups.closed = popups.open.take().map(|open| (open.panel, at));
                cx.notify();
            });
        });
    Some(popout.into_any_element())
}
