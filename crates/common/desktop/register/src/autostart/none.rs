pub fn enabled() -> bool {
    false
}

pub fn write(_: &[String]) -> std::io::Result<()> {
    Err(std::io::Error::other(
        "starting at sign-in isn't supported here",
    ))
}

pub fn remove() -> std::io::Result<()> {
    Ok(())
}
