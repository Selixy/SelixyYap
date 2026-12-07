use selixyyap_core::application::network_link;

pub(crate) fn boosts_page(server: &str) -> String {
    format!("{}/boosts", network_link(server))
}

#[cfg(test)]
mod tests {
    use super::boosts_page;

    #[test]
    fn leads_to_the_boosts_page_of_the_server() {
        assert_eq!(
            boosts_page("discord:10"),
            "https://discord.com/channels/10/boosts"
        );
    }
}
