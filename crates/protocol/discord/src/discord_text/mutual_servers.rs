use selixyyap_discord::{marked::MarkedServer, profile::MutualServer};
use selixyyap_model::chat::ProfileServer;

use crate::discord;

pub(super) fn mutual_servers(
    rail: &[MarkedServer],
    mutual: Vec<MutualServer>,
) -> Vec<ProfileServer> {
    let mut nicks: std::collections::HashMap<String, Option<String>> = mutual
        .into_iter()
        .map(|mutual| (mutual.id, mutual.nick))
        .collect();
    rail.iter()
        .filter_map(|server| {
            let nick = nicks.remove(&server.id)?;
            Some(ProfileServer {
                id: discord::server_id(&server.id),
                name: server.name.clone(),
                icon: server.icon.clone(),
                banner: server.banner.clone(),
                members: server.member_count,
                channels: server.text_channels.len() + server.voice_channels.len(),
                nick,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use selixyyap_discord::{marked::MarkedServer, profile::MutualServer, ready::Server};

    use super::mutual_servers;

    #[test]
    fn follows_the_server_list_rather_than_the_profile() {
        let rail = ["1", "2", "3"].map(|id| MarkedServer {
            server: std::sync::Arc::new(Server {
                id: id.to_owned(),
                name: id.to_owned(),
                ..Server::default()
            }),
            ..MarkedServer::default()
        });
        let mutual = ["3", "1"].map(|id| MutualServer {
            id: id.to_owned(),
            nick: None,
        });
        let names: Vec<String> = mutual_servers(&rail, mutual.to_vec())
            .into_iter()
            .map(|server| server.name)
            .collect();
        assert_eq!(names, ["1", "3"]);
    }
}
