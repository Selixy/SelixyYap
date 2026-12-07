use selixyyap_chat::people::Status;
use selixyyap_core::chat::Presence;

use super::shape::HeaderShape;

pub(super) fn header_height(bubble: bool, shape: HeaderShape) -> f32 {
    if bubble { shape.bubbled } else { shape.rest }
}

pub(super) fn shown_status(presence: Option<Presence>) -> Status {
    presence.map_or(Status::Offline, Status::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_bubble_makes_the_header_taller() {
        assert_eq!(header_height(true, HeaderShape::PANEL), 148.0);
        assert_eq!(header_height(false, HeaderShape::PANEL), 144.0);
    }

    #[test]
    fn an_unknown_presence_shows_as_offline() {
        assert_eq!(shown_status(None), Status::Offline);
    }
}
