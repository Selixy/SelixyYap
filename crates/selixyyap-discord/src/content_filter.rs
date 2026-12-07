use crate::privacy::{Privacy, varint_of};
use crate::settings::{VARINT, message, put_varint, wrapped_varint};

const MATURE: u64 = 29;
const GRAPHIC: u64 = 32;
const LEGACY_FILTER: u64 = 19;
const GUILDS: u64 = 1;
const FRIEND_DMS: u64 = 2;
const OTHER_DMS: u64 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Media {
    Mature,
    Graphic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Redaction {
    Show = 1,
    Blur = 2,
    Block = 3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Filters {
    pub friend_dms: Redaction,
    pub other_dms: Redaction,
    pub guilds: Redaction,
}

impl Media {
    pub(crate) fn field(self) -> u64 {
        match self {
            Self::Mature => MATURE,
            Self::Graphic => GRAPHIC,
        }
    }

    fn defaults(self, adult: bool, legacy: u64) -> Filters {
        use Redaction::{Block, Blur, Show};
        let open = if adult { Show } else { Blur };
        let (friend_dms, other_dms) = match (self, legacy) {
            (Self::Graphic, _) => (open, Block),
            (Self::Mature, 0) => (open, open),
            (Self::Mature, 2) => (Block, Block),
            (Self::Mature, _) => (open, Block),
        };
        Filters {
            friend_dms,
            other_dms,
            guilds: open,
        }
    }
}

impl Filters {
    pub(crate) fn encode(self) -> Vec<u8> {
        let mut out = Vec::new();
        for (number, value) in [
            (GUILDS, self.guilds),
            (FRIEND_DMS, self.friend_dms),
            (OTHER_DMS, self.other_dms),
        ] {
            put_varint(&mut out, number << 3 | VARINT);
            put_varint(&mut out, value as u64);
        }
        out
    }
}

impl Privacy {
    pub fn content_filters(&self, media: Media, adult: bool) -> Filters {
        let legacy = message(self.text(), LEGACY_FILTER).map_or(1, wrapped_varint);
        let default = media.defaults(adult, legacy);
        let kept = message(self.text(), media.field()).unwrap_or_default();
        let read = |number, otherwise| match varint_of(kept, number) {
            Some(1) => Redaction::Show,
            Some(2) => Redaction::Blur,
            Some(3) => Redaction::Block,
            _ => otherwise,
        };
        Filters {
            friend_dms: read(FRIEND_DMS, default.friend_dms),
            other_dms: read(OTHER_DMS, default.other_dms),
            guilds: read(GUILDS, default.guilds),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::privacy::{Change, write};

    #[test]
    fn unset_filters_follow_the_age_and_a_written_one_is_read_back() {
        let mut privacy = Privacy::default();
        let adult = privacy.content_filters(Media::Mature, true);
        assert_eq!(adult.friend_dms, Redaction::Show);
        assert_eq!(adult.other_dms, Redaction::Block);
        assert_eq!(
            privacy.content_filters(Media::Mature, false).guilds,
            Redaction::Blur
        );
        let chosen = Filters {
            guilds: Redaction::Blur,
            ..adult
        };
        privacy.update(&write("", &Change::ContentFilter(Media::Mature, chosen)));
        assert_eq!(privacy.content_filters(Media::Mature, true), chosen);
        let graphic = privacy.content_filters(Media::Graphic, true);
        assert_eq!(graphic.guilds, Redaction::Show);
    }
}
