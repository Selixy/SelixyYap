use crate::*;

const CHANNEL_LINK: &str = "selixyyap:channel/";
const CHANNEL_SIGN: &str = "#";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceIcon {
    Channel,
    Chevron,
    Message,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Piece {
    Text(String),
    Icon(PlaceIcon),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Placed {
    pub pieces: Vec<Piece>,
    pub italic: bool,
}

impl PlaceIcon {
    pub fn copy(self) -> &'static str {
        match self {
            PlaceIcon::Channel => CHANNEL_SIGN,
            PlaceIcon::Chevron => " › ",
            PlaceIcon::Message => "💬",
        }
    }
}

pub fn with_places(body: &mut Body, color: u32, label: &dyn Fn(&str) -> Option<Placed>) {
    for part in &mut body.parts {
        let runs = std::mem::take(&mut part.runs);
        part.runs = runs
            .into_iter()
            .flat_map(|run| match placed(&run, label) {
                Some(placed) => pieces(&run, placed, color),
                None => vec![run],
            })
            .collect();
    }
}

fn placed(run: &Run, label: &dyn Fn(&str) -> Option<Placed>) -> Option<Placed> {
    let link = run.link.as_deref()?;
    if run.code || run.hidden || run.icon.is_some() {
        return None;
    }
    if link.starts_with(CHANNEL_LINK) && run.color.is_some() {
        let name = run.text.strip_prefix(CHANNEL_SIGN)?;
        return Some(Placed {
            pieces: vec![
                Piece::Icon(PlaceIcon::Channel),
                Piece::Text(name.to_owned()),
            ],
            italic: false,
        });
    }
    if run.color.is_some() || run.text != link {
        return None;
    }
    label(link)
}

fn pieces(run: &Run, placed: Placed, color: u32) -> Vec<Run> {
    let color = run.color.unwrap_or(color);
    placed
        .pieces
        .into_iter()
        .map(|piece| {
            let (text, icon) = match piece {
                Piece::Text(text) => (text, None),
                Piece::Icon(icon) => (icon.copy().to_owned(), Some(icon)),
            };
            Run {
                text,
                icon,
                color: Some(color),
                italic: run.italic || placed.italic,
                ..run.clone()
            }
        })
        .collect()
}
