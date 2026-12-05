mod read;
mod reader;

pub(in crate::paste) use read::*;

use std::time::Duration;

const PATIENCE: Duration = Duration::from_secs(5);

const TEXT: [&str; 6] = [
    "UTF8_STRING",
    "text/plain;charset=utf-8",
    "text/plain;charset=UTF-8",
    "STRING",
    "TEXT",
    "text/plain",
];
