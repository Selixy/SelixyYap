mod bitmap;
mod uris;

#[cfg(any(windows, test))]
pub(super) use bitmap::bitmap;
pub use uris::files;
#[cfg(test)]
pub(super) use uris::percent_decode;
