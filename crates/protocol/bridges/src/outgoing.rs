pub fn readable(body: &str) -> String {
    let mut out = String::with_capacity(body.len());
    let mut rest = body;
    while let Some(start) = rest.find("<@") {
        let Some(end) = rest[start..].find('>') else {
            break;
        };
        let token = &rest[start + 2..start + end];
        out.push_str(&rest[..start]);
        match token.split_once('|') {
            Some((_, name)) => {
                out.push('@');
                out.push_str(name);
            }
            None => out.push_str(&rest[start..=start + end]),
        }
        rest = &rest[start + end + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::readable;

    #[test]
    fn a_mention_reads_as_its_name() {
        assert_eq!(readable("hi <@wa:1:33@s.whatsapp.net|Arsu> come"), "hi @Arsu come");
        assert_eq!(readable("no mention"), "no mention");
        assert_eq!(readable("broken <@x|y"), "broken <@x|y");
    }
}
