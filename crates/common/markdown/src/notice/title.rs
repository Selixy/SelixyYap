const TITLE_LIMIT: usize = 50;

pub(super) fn poll_title(question: &str) -> String {
    if question.chars().count() <= TITLE_LIMIT {
        return question.to_owned();
    }
    let kept: String = question.chars().take(TITLE_LIMIT - 1).collect();
    let kept = kept.trim_end_matches(|end: char| end.is_whitespace() || end == '.');
    format!("{kept}…")
}

#[cfg(test)]
mod tests {
    use super::poll_title;

    #[test]
    fn a_long_question_is_cut_as_the_web_client_cuts_it() {
        assert_eq!(poll_title("Quand ?"), "Quand ?");
        let long = format!("{} . {}", "a".repeat(46), "b".repeat(10));
        assert_eq!(poll_title(&long), format!("{}…", "a".repeat(46)));
    }
}
