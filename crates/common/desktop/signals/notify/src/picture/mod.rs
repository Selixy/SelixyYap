#[cfg(any(target_os = "linux", test))]
mod round;
#[cfg(test)]
mod tests;
#[cfg(any(windows, test))]
mod text;

#[cfg(target_os = "linux")]
pub(crate) use round::round;
#[cfg(windows)]
pub(crate) use text::*;
