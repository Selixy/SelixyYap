pub const OPEN_LINK: &str = "--open-link";

pub fn flag_argument(arguments: &mut Vec<String>, flag: &str) -> bool {
    let before = arguments.len();
    arguments.retain(|argument| argument != flag);
    arguments.len() != before
}

pub fn handed_link(arguments: &mut Vec<String>) -> Result<Option<String>, usize> {
    let Some(index) = arguments.iter().position(|argument| argument == OPEN_LINK) else {
        return Ok(None);
    };
    let mut handed = arguments.split_off(index);
    match handed.len() {
        1 => Ok(None),
        2 => Ok(handed.pop()),
        count => Err(count - 1),
    }
}

pub fn link_arguments(
    arguments: &mut Vec<String>,
    written: impl Fn(&str) -> Option<String>,
) -> Vec<String> {
    arguments
        .extract_if(.., |argument| {
            argument.split_once(':').is_some_and(|(scheme, _)| {
                scheme.eq_ignore_ascii_case("discord") || scheme.eq_ignore_ascii_case("selixyyap")
            }) || written(argument).is_some()
        })
        .collect()
}
