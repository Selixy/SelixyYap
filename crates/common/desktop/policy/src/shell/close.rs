use selixyyap_layout::Layout;

pub fn closes_to_tray(layout: &Layout, tray_available: bool) -> bool {
    layout.prefs.close_to_tray.unwrap_or(true) && tray_available
}

pub fn starts_hidden(background: bool, preview: bool, restores: bool, link: bool) -> bool {
    background && !preview && restores && !link
}

pub fn starts_in_tray(background: bool, tray_available: Option<bool>) -> bool {
    background && tray_available.is_some_and(|available| !cfg!(windows) || available)
}
