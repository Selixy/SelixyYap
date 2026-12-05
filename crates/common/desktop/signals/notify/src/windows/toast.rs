use std::path::Path;

use ::windows::{
    Data::Xml::Dom::XmlDocument,
    Foundation::TypedEventHandler,
    UI::Notifications::{ToastNotification, ToastNotificationManager, ToastNotifier},
    core::HSTRING,
};
use anyhow::Context;
use image::ImageEncoder;
use selixyyap_core::chat::{Alert, Picture};
use selixyyap_desktop_register::protocol::set_string;
use selixyyap_instance::APP_ID;

use crate::{
    Opened, Style,
    notifier::body,
    picture::{file_uri, icon_png, xml_text},
};

pub(super) fn register(folder: &Path) -> anyhow::Result<ToastNotifier> {
    std::fs::create_dir_all(folder).context("making the notifications folder")?;
    let icon = folder.join("icon.png");
    let png = icon_png().context("SelixyYap's icon has no 256-pixel picture")?;
    if std::fs::read(&icon).ok().as_deref() != Some(png) {
        std::fs::write(&icon, png).context("writing the notification icon")?;
    }
    let key = format!(r"Software\Classes\AppUserModelId\{}", APP_ID);
    set_string(&key, Some("DisplayName"), "SelixyYap").context("registering SelixyYap's name")?;
    let icon = icon
        .to_str()
        .context("the data folder's path isn't Unicode")?;
    set_string(&key, Some("IconUri"), icon).context("registering SelixyYap's icon")?;
    ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(APP_ID))
        .context("starting toasts")
}

pub(super) fn show(
    notifier: &ToastNotifier,
    alert: &Alert,
    style: Style,
    picture: Option<&Path>,
    opened: Opened,
) -> ::windows::core::Result<ToastNotification> {
    let picture = picture
        .and_then(Path::to_str)
        .map(|path| {
            format!(
                r#"<image placement="appLogoOverride" hint-crop="circle" src="{}"/>"#,
                xml_text(&file_uri(path))
            )
        })
        .unwrap_or_default();
    let xml = format!(
        r#"<toast><visual><binding template="ToastGeneric">{picture}<text>{}</text><text>{}</text></binding></visual><audio silent="true"/></toast>"#,
        xml_text(&alert.title),
        xml_text(&body(alert, style)),
    );
    let document = XmlDocument::new()?;
    document.LoadXml(&HSTRING::from(xml))?;
    let toast = ToastNotification::CreateToastNotification(&document)?;
    let room = alert.room.clone();
    toast.Activated(&TypedEventHandler::new(move |_, _| {
        opened(room.clone());
        Ok(())
    }))?;
    notifier.Show(&toast)?;
    Ok(toast)
}

pub(super) fn save(picture: &Picture, path: &Path) -> image::ImageResult<()> {
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    image::codecs::png::PngEncoder::new(file).write_image(
        &picture.rgba,
        picture.width,
        picture.height,
        image::ExtendedColorType::Rgba8,
    )
}
