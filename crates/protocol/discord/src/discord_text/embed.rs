use selixyyap_model::{
    chat::{Embed, EmbedField},
    mention::Mentioned,
};

pub(super) fn chat_embed(
    embed: &selixyyap_discord::embed::Embed,
    render: impl Fn(&str) -> (String, Vec<Mentioned>),
) -> Embed {
    let text = |text: &Option<String>| text.clone().unwrap_or_default();
    let (description, description_mentions) =
        render(embed.description.as_deref().unwrap_or_default());
    Embed {
        color: embed.color,
        provider: text(&embed.provider),
        author: text(&embed.author),
        title: render(embed.title.as_deref().unwrap_or_default()).0,
        url: text(&embed.url),
        description,
        description_mentions,
        fields: embed
            .fields
            .iter()
            .map(|field| {
                let (value, value_mentions) = render(&field.value);
                EmbedField {
                    name: render(&field.name).0,
                    value,
                    value_mentions,
                    inline: field.inline,
                }
            })
            .collect(),
        footer: text(&embed.footer),
        video: embed.video,
    }
}

#[cfg(test)]
mod tests {
    use selixyyap_model::mention::{Mentioned, Target};

    use super::chat_embed;

    #[test]
    fn an_embed_keeps_the_mentions_of_its_description_and_values() {
        let source = selixyyap_discord::embed::Embed {
            description: Some("by @Alex".to_owned()),
            fields: vec![selixyyap_discord::embed::Field {
                name: "who".to_owned(),
                value: "@Alex".to_owned(),
                inline: false,
            }],
            ..Default::default()
        };
        let shown = chat_embed(&source, |text| {
            let mentions = text.find("@Alex").map(|at| Mentioned {
                text: "@Alex".to_owned(),
                target: Target::User("1".to_owned()),
                color: None,
                at: vec![at],
            });
            (text.to_owned(), mentions.into_iter().collect())
        });
        assert_eq!(shown.description_mentions[0].at, [3]);
        assert_eq!(shown.fields[0].value_mentions[0].at, [0]);
    }
}
