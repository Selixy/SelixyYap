#[cfg(feature = "discord")]
pub mod clip;
pub mod audio_io;
pub mod logging;
#[cfg(feature = "discord")]
pub mod lottie;
pub mod moving;
#[cfg(feature = "discord")]
pub mod playback;
#[cfg(feature = "discord")]
pub mod stream_audio;
#[cfg(feature = "discord")]
pub mod stream_worker;
#[cfg(feature = "discord")]
pub mod sandbox;
#[cfg(feature = "discord")]
pub mod still;
#[cfg(feature = "discord")]
pub mod video;
#[cfg(feature = "discord")]
pub mod video_player;
#[cfg(feature = "discord")]
pub mod voice_message;
pub use selixyyap_model::volume;

pub fn init_tls() -> anyhow::Result<()> {
    rustls::crypto::aws_lc_rs::default_provider()
        .install_default()
        .map_err(|_| anyhow::anyhow!("could not initialize the TLS provider"))
}
