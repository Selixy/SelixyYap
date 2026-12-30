#![recursion_limit = "256"]
#![cfg_attr(windows, windows_subsystem = "windows")]

mod build_info;
mod translations;

use anyhow::{Context, Result};
use selixyyap_core::{cli, runtime::BackgroundRuntime};
use selixyyap_desktop_register::protocol;

const RELEASE_DISCORD_LINKS: &str = "--release-discord-links";

fn main() -> Result<()> {
    selixyyap_instance::fix_mmap_threshold();
    if let Some(ran) = selixyyap_instance::run_stream_worker() {
        return ran;
    }
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.as_slice() {
        [argument] if argument == RELEASE_DISCORD_LINKS => {
            protocol::set_discord_enabled(&selixyyap_core::default_directory()?, false)
                .context("could not give Discord links back")
        }
        [argument] if argument == "--smoke-test" => smoke_test(),
        [argument] if argument == "--audio-devices" => cli::audio_devices(),
        [argument] if argument == "--version" || argument == "-V" => {
            println!("{}", build_info::current().summary());
            Ok(())
        }
        [argument] if argument == "--help" || argument == "-h" => {
            println!("{}", help());
            Ok(())
        }
        _ => {
            selixyyap_core::i18n::set_built_in(translations::TEXTS);
            selixyyap_gpui::run(&arguments, build_info::current())
        }
    }
}

fn smoke_test() -> Result<()> {
    selixyyap_core::init_tls()?;
    let runtime = BackgroundRuntime::new().context("could not start background workers")?;
    runtime.block_on(runtime.spawn(selixyyap_core::check_build()))?;
    println!(
        "SelixyYap {}: Tokio, LiveKit, Discord voice build check passed.",
        env!("CARGO_PKG_VERSION"),
    );
    Ok(())
}

fn help() -> &'static str {
    "Usage: selixyyap [--preview] [--data-dir PATH] [--background] [LINK]\n\
     \x20      selixyyap [--smoke-test | --audio-devices | --version | --help | --release-discord-links]\n\
     \n\
     Without arguments, opens SelixyYap's window and restores a saved session.\n\
     --preview opens local sample conversations without connecting to a network.\n\
     --data-dir uses another data folder.\n\
     --background starts in the system tray with a saved session, as starting at sign-in does.\n\
     LINK opens a Discord server, channel, message, profile or invite link in SelixyYap.\n\
     --release-discord-links gives discord:// links back to the app that had them, as uninstalling does.\n\
     --smoke-test checks the linked stack without signing in or opening audio devices.\n\
     --audio-devices lists native audio devices and cameras without recording.\n\
     --version prints which build this is: its version, whether it is a stable release, a nightly or a development build, and its commit."
}
