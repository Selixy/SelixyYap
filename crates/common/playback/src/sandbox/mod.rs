mod confine;
mod serve;
#[cfg(test)]
mod tests;
mod worker;

pub use confine::confine;
pub use serve::run;
pub use worker::{animation, frames, isolate, sound};

pub const ARGUMENT: &str = "--decode-worker";

const ANIMATION: u8 = 1;
const FRAMES: u8 = 2;
const SOUND: u8 = 3;
const LARGEST: u64 = 256 * 1024 * 1024;
const HEAD: usize = 17;
