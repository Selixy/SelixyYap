use selixyyap_core::chat::ProfileFrameLayer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameKind {
    Staple,
    Rail,
    Border,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameAnchor {
    Top,
    Center,
    Bottom,
}

#[derive(Clone, Copy, Debug)]
pub struct FrameSlot<'a> {
    pub src: &'a str,
    pub kind: FrameKind,
    pub anchor: FrameAnchor,
    pub front: bool,
}

pub fn frame_slots(
    frame: &[ProfileFrameLayer],
    large: bool,
) -> impl Iterator<Item = FrameSlot<'_>> {
    frame.iter().filter_map(move |layer| {
        let kind = match layer.kind.as_str() {
            "staple" => FrameKind::Staple,
            "rail" => FrameKind::Rail,
            "border" => FrameKind::Border,
            _ => return None,
        };
        let anchor = match layer.anchor.as_str() {
            "bottom" => FrameAnchor::Bottom,
            "center" => FrameAnchor::Center,
            _ => FrameAnchor::Top,
        };
        if large && kind == FrameKind::Staple && anchor == FrameAnchor::Bottom {
            return None;
        }
        Some(FrameSlot {
            src: &layer.src,
            kind,
            anchor,
            front: layer.front,
        })
    })
}
