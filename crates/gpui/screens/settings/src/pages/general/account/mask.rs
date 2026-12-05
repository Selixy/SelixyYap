// Hides an e-mail address or a phone number the way Discord's client does.

const HIDDEN: char = '*';
const VISIBLE_DIGITS: usize = 4;

pub(super) fn email(address: &str) -> String {
    match address.split_once('@') {
        Some((name, domain)) => {
            let hidden: String = name.chars().map(|_| HIDDEN).collect();
            format!("{hidden}@{domain}")
        }
        None => address.chars().map(|_| HIDDEN).collect(),
    }
}

pub(super) fn phone(number: &str) -> String {
    let count = number.chars().count();
    number
        .chars()
        .enumerate()
        .map(|(place, digit)| {
            if place + VISIBLE_DIGITS < count {
                HIDDEN
            } else {
                digit
            }
        })
        .collect()
}
