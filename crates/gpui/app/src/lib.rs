mod link;
mod system;
mod window;

pub fn run(arguments: &[String]) -> anyhow::Result<()> {
    selixyyap_instance::init_logging(arguments);
    let arguments = link::Arguments::read(arguments)?;
    if let Some(launched) = link::start(arguments)? {
        window::run(launched);
    }
    Ok(())
}
