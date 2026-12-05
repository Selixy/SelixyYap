use selixyyap_core::i18n::tr;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Standard,
    Left,
    Right,
    Numpad,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pressed<'a> {
    Character(&'a str),
    Named(&'a str),
    Unidentified,
}

pub fn key_name(pressed: Pressed<'_>, side: Side, physical: Option<&str>) -> String {
    let side = match side {
        Side::Left => "Left ",
        Side::Right => "Right ",
        Side::Numpad => "Numpad ",
        Side::Standard => "",
    };
    match pressed {
        Pressed::Character(text) => format!("{side}{}", text.to_uppercase()),
        Pressed::Named(named) => {
            let named = match named {
                "Control" => "Ctrl",
                "Super" | "Meta" => "Super",
                "ArrowUp" => "Up",
                "ArrowDown" => "Down",
                "ArrowLeft" => "Left",
                "ArrowRight" => "Right",
                named => named,
            };
            format!("{side}{named}")
        }
        Pressed::Unidentified => physical.map_or_else(
            || tr("settings.keybinds.unknown_key").to_owned(),
            str::to_owned,
        ),
    }
}

pub fn trigger(pressed: Pressed<'_>, side: Side) -> Option<String> {
    if !cfg!(target_os = "linux") {
        return None;
    }
    let right = side == Side::Right;
    let sided =
        |left: &str, right_name: &str| Some(if right { right_name } else { left }.to_owned());
    match pressed {
        Pressed::Character(text) => {
            let mut chars = text.chars();
            let (Some(char), None) = (chars.next(), chars.next()) else {
                return None;
            };
            let name = xkeysym::Keysym::from_char(char).name()?;
            Some(name.strip_prefix("XK_").unwrap_or(name).to_owned())
        }
        Pressed::Named(named) => named_trigger(named, &sided),
        Pressed::Unidentified => None,
    }
}

fn named_trigger(named: &str, sided: &dyn Fn(&str, &str) -> Option<String>) -> Option<String> {
    let fixed = |name: &str| Some(name.to_owned());
    match named {
        "Control" => sided("Control_L", "Control_R"),
        "Shift" => sided("Shift_L", "Shift_R"),
        "Alt" => sided("Alt_L", "Alt_R"),
        "Super" | "Meta" => sided("Super_L", "Super_R"),
        "AltGraph" => fixed("ISO_Level3_Shift"),
        "CapsLock" => fixed("Caps_Lock"),
        "ScrollLock" => fixed("Scroll_Lock"),
        "NumLock" => fixed("Num_Lock"),
        "PageUp" => fixed("Prior"),
        "PageDown" => fixed("Next"),
        "Space" => fixed("space"),
        "Enter" => fixed("Return"),
        "Backspace" => fixed("BackSpace"),
        "ArrowUp" => fixed("Up"),
        "ArrowDown" => fixed("Down"),
        "ArrowLeft" => fixed("Left"),
        "ArrowRight" => fixed("Right"),
        "ContextMenu" => fixed("Menu"),
        "Tab" | "Insert" | "Delete" | "Home" | "End" | "Pause" => fixed(named),
        other => {
            let function = other.starts_with('F') && other[1..].parse::<u8>().is_ok();
            function.then(|| other.to_owned())
        }
    }
}
