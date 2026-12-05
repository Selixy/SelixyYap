// Les lettres d'un avatar ou d'un serveur sans image, et un texte sur une ligne.

const LETTERS: usize = 3;
const UNNAMED: &str = "?";

pub fn initials(name: &str) -> String {
    name.chars()
        .next()
        .map_or_else(|| UNNAMED.into(), |first| first.to_uppercase().collect())
}

pub fn server_initials(name: &str) -> String {
    let letters: String = name
        .split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(LETTERS)
        .flat_map(char::to_uppercase)
        .collect();
    if letters.is_empty() {
        UNNAMED.into()
    } else {
        letters
    }
}

pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}
