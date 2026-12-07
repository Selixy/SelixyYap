use crate::i18n::language;

fn written(amount: u64, exponent: u32, currency: &str, french: bool) -> String {
    let unit = 10_u64.pow(exponent);
    let symbol = match currency {
        "eur" => "€".to_owned(),
        "usd" => "$".to_owned(),
        "gbp" => "£".to_owned(),
        other => other.to_uppercase(),
    };
    let width = exponent as usize;
    let (whole, part) = (amount / unit, amount % unit);
    let mut number = whole.to_string();
    if width > 0 {
        let separator = if french { ',' } else { '.' };
        number = format!("{number}{separator}{part:0width$}");
    }
    if french {
        format!("{number}\u{a0}{symbol}")
    } else {
        format!("{symbol}{number}")
    }
}

pub fn money(amount: u64, exponent: u32, currency: &str) -> String {
    written(amount, exponent, currency, language().code() == "fr")
}

#[cfg(test)]
mod tests {
    use super::written;

    #[test]
    fn writes_the_price_as_each_language_does() {
        assert_eq!(written(3548, 2, "eur", true), "35,48\u{a0}€");
        assert_eq!(written(0, 2, "eur", true), "0,00\u{a0}€");
        assert_eq!(written(499, 2, "usd", false), "$4.99");
        assert_eq!(written(500, 0, "jpy", false), "JPY500");
    }
}
