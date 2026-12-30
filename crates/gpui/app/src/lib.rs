mod link;
mod system;
mod window;

use selixyyap_desktop_update::build_info::BuildInfo;

pub fn run(arguments: &[String], build: BuildInfo<'static>) -> anyhow::Result<()> {
    selixyyap_instance::init_logging(arguments);
    let arguments = link::Arguments::read(arguments)?;
    if let Some(launched) = link::start(arguments)? {
        window::run(launched, build);
    }
    Ok(())
}
