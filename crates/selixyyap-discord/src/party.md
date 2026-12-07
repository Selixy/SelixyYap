# `party.rs`

Who may join the account's game without asking: `PreloadedUserSettings.privacy`, fields 1
(`allow_activity_party_privacy_friends`) and 2 (`allow_activity_party_privacy_voice_channel`),
two `BoolValue` that the web client reads as true when absent. The change is
`privacy::Change::PartyJoin`, sent like the other privacy changes.
