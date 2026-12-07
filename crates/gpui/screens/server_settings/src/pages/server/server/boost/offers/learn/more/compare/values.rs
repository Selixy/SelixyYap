use selixyyap_core::i18n::{fill, tr};

#[derive(Clone, Copy)]
pub(crate) enum Value {
    Count(u32),
    Share(u32, u32),
    Audio(u32),
    Upload(u32),
    Word(&'static str),
    Yes,
    No,
}

pub(crate) type Row = (&'static str, [Value; 4]);

use Value::{Audio, Count, No, Share, Upload, Word, Yes};

pub(crate) const ROWS: [Row; 12] = [
    (
        "server_settings.boost.learn_row_emoji",
        [Count(50), Count(100), Count(150), Count(250)],
    ),
    (
        "server_settings.boost.learn_row_stickers",
        [Count(5), Count(15), Count(30), Count(60)],
    ),
    (
        "server_settings.boost.learn_row_soundboard",
        [Count(8), Count(24), Count(36), Count(48)],
    ),
    (
        "server_settings.boost.learn_row_share",
        [
            Share(720, 30),
            Share(720, 60),
            Share(1440, 60),
            Share(1440, 60),
        ],
    ),
    (
        "server_settings.boost.learn_row_audio",
        [Audio(96), Audio(128), Audio(256), Audio(384)],
    ),
    (
        "server_settings.boost.learn_row_upload",
        [Upload(10), Upload(10), Upload(50), Upload(100)],
    ),
    (
        "server_settings.boost.learn_row_seats",
        [Count(50), Count(50), Count(150), Count(300)],
    ),
    (
        "server_settings.boost.learn_animated_icon",
        [No, Yes, Yes, Yes],
    ),
    (
        "server_settings.boost.learn_row_splash",
        [No, Yes, Yes, Yes],
    ),
    (
        "server_settings.boost.learn_banner",
        [
            No,
            No,
            Word("server_settings.boost.learn_static"),
            Word("server_settings.boost.learn_animated"),
        ],
    ),
    ("server_settings.boost.learn_role_icons", [No, No, Yes, Yes]),
    ("server_settings.boost.learn_row_vanity", [No, No, No, Yes]),
];

impl Value {
    pub(crate) fn words(self) -> Option<String> {
        let one = |key, number: u32| fill(tr(key), &[&number.to_string()]);
        match self {
            Count(number) => Some(number.to_string()),
            Share(lines, frames) => Some(fill(
                tr("server_settings.boost.learn_share"),
                &[&lines.to_string(), &frames.to_string()],
            )),
            Audio(rate) => Some(one("server_settings.boost.learn_kbps", rate)),
            Upload(size) => Some(one("server_settings.boost.learn_megabytes", size)),
            Word(key) => Some(tr(key).to_string()),
            Yes | No => None,
        }
    }
}
