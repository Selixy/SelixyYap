use std::{
    io,
    path::{Path, PathBuf},
};

use selixyyap_instance::APP_ID;

use super::{data_dirs, quoted, write, xdg_home};

pub(super) const ENTRY: &str =
    include_str!("../../../../../../packaging/linux/dev.selixy.SelixyYap.desktop");
pub(super) const ICON: &[u8] = include_bytes!("../../../../../../packaging/icon.svg");

pub fn appimage(exe: &Path) -> Option<PathBuf> {
    let mount = std::env::var_os("APPDIR")?;
    let image = std::env::var_os("APPIMAGE")?;
    exe.starts_with(mount).then(|| PathBuf::from(image))
}

pub fn install() {
    let Some(image) = std::env::current_exe().ok().and_then(|exe| appimage(&exe)) else {
        return;
    };
    let Some(data) = xdg_home("XDG_DATA_HOME", ".local/share") else {
        return;
    };
    match install_in(&data, &data_dirs(), &image) {
        Ok(true) => tracing::info!(appimage = %image.display(), "added SelixyYap to the app menu"),
        Ok(false) => {}
        Err(error) => tracing::warn!(%error, "could not add SelixyYap to the app menu"),
    }
}

pub(crate) fn install_in(data: &Path, system: &[PathBuf], image: &Path) -> io::Result<bool> {
    let image = image
        .to_str()
        .filter(|image| !image.contains(['\n', '\r']))
        .ok_or_else(|| io::Error::other("the AppImage's path can't go in a desktop entry"))?;
    let name = format!("{APP_ID}.desktop");
    let applications = data.join("applications");
    let path = applications.join(&name);
    let icon = data
        .join("icons/hicolor/scalable/apps")
        .join(format!("{APP_ID}.svg"));
    let text = entry(image);
    let icon_current = std::fs::read(&icon).is_ok_and(|bytes| bytes == ICON);
    if icon_current && std::fs::read_to_string(&path).is_ok_and(|current| current == text) {
        return Ok(false);
    }
    if system
        .iter()
        .any(|folder| folder.join("applications").join(&name).exists())
    {
        return Ok(false);
    }
    if managed(&applications, &name, image)? {
        return Ok(false);
    }
    if !icon_current {
        write(&icon, ICON)?;
    }
    write(&path, text.as_bytes())?;
    Ok(true)
}

fn entry(image: &str) -> String {
    let tried = image.replace('\\', "\\\\");
    ENTRY.replace(
        "\nExec=selixyyap --open-link %u\n",
        &format!("\nTryExec={tried}\nExec={} --open-link %u\n", quoted(image)),
    )
}

fn managed(applications: &Path, ours: &str, image: &str) -> io::Result<bool> {
    let entries = match std::fs::read_dir(applications) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(false),
        entries => entries?,
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if name == ours || !name.ends_with(".desktop") {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(entry.path()) else {
            continue;
        };
        if text
            .lines()
            .any(|line| line.starts_with("Exec=") && line.contains(image))
        {
            return Ok(true);
        }
    }
    Ok(false)
}
