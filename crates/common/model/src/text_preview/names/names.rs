const PREVIEWABLE: &str = include_str!("extensions.txt");
const MARKDOWN: [&str; 4] = ["markdown", "md", "mkd", "mkdown"];

pub fn extension(name: &str) -> &str {
    name.rsplit('.').next().unwrap_or(name)
}

pub fn previewable(name: &str) -> bool {
    let extension = extension(name);
    PREVIEWABLE.lines().any(|known| known == extension)
}

pub fn markdown_name(name: &str) -> bool {
    MARKDOWN.contains(&extension(name))
}
