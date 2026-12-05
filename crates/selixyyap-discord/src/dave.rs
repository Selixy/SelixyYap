use std::{
    collections::{HashMap, HashSet},
    num::NonZeroU16,
};

use davey::{Codec, DaveSession, MediaType, ProposalsOperationType, SessionStatus};

use crate::rtp;
use serenity_voice_model::{
    Event,
    payload::{
        DaveMlsCommitWelcome, DaveMlsInvalidCommitWelcome, DaveMlsKeyPackage,
        DaveMlsProposalsOperationType, DaveTransitionReady,
    },
};

#[derive(Debug)]
pub enum Out {
    Json(Event),
    Binary(Event),
}

pub struct Dave {
    user_id: u64,
    channel_id: u64,
    session: Option<DaveSession>,
    version: u16,
    pending: HashMap<u16, u16>,
    users: HashSet<u64>,
    pub unreadable: Option<String>,
}

impl Dave {
    pub fn new(user_id: u64, channel_id: u64) -> Self {
        Self {
            user_id,
            channel_id,
            session: None,
            version: 0,
            pending: HashMap::new(),
            users: HashSet::from([user_id]),
            unreadable: None,
        }
    }

    pub fn recognise(&mut self, user: u64) {
        self.users.insert(user);
    }

    pub fn start(&mut self, version: u16) -> Vec<Out> {
        self.version = version;
        self.reinit()
    }

    pub fn encrypt(&mut self, codec: rtp::Codec, frame: &[u8]) -> Option<Vec<u8>> {
        let codec = match codec {
            rtp::Codec::Vp8 => Codec::VP8,
            rtp::Codec::H264 => Codec::H264,
            rtp::Codec::H265 => Codec::H265,
            rtp::Codec::Av1 => Codec::AV1,
        };
        if self.version != 0
            && let Some(session) = self.session.as_mut()
            && session.is_ready()
        {
            return match session.encrypt(MediaType::VIDEO, codec, frame) {
                Ok(encrypted) => Some(encrypted.into_owned()),
                Err(error) => {
                    tracing::warn!(?error, "could not end-to-end encrypt a frame");
                    None
                }
            };
        }
        Some(frame.to_vec())
    }

    pub fn encrypt_opus(&mut self, frame: &[u8]) -> Option<Vec<u8>> {
        if self.version != 0
            && let Some(session) = self.session.as_mut()
            && session.is_ready()
        {
            return match session.encrypt_opus(frame) {
                Ok(encrypted) => Some(encrypted.into_owned()),
                Err(error) => {
                    tracing::warn!(?error, "could not end-to-end encrypt sound");
                    None
                }
            };
        }
        Some(frame.to_vec())
    }

    pub fn decrypt(&mut self, sender: u64, frame: Vec<u8>) -> Option<Vec<u8>> {
        self.decrypt_media(sender, MediaType::VIDEO, frame)
    }

    pub fn decrypt_opus(&mut self, sender: u64, frame: Vec<u8>) -> Option<Vec<u8>> {
        self.decrypt_media(sender, MediaType::AUDIO, frame)
    }

    fn decrypt_media(&mut self, sender: u64, media: MediaType, frame: Vec<u8>) -> Option<Vec<u8>> {
        if self.version == 0 {
            return Some(frame);
        }
        let Some(session) = self.session.as_mut().filter(|session| session.is_ready()) else {
            if frame.len() < 11 || !frame.ends_with(&[0xfa, 0xfa]) {
                return Some(frame);
            }
            self.unreadable = Some("not in the group yet".to_owned());
            return None;
        };
        match session.decrypt(sender, media, &frame) {
            Ok(decrypted) => Some(decrypted),
            Err(error) => {
                self.unreadable = Some(format!("{error:?}"));
                None
            }
        }
    }

    pub fn encrypting(&self) -> bool {
        self.version != 0 && self.session.as_ref().is_some_and(DaveSession::is_ready)
    }

    pub fn privacy_code(&self) -> Option<&str> {
        self.session
            .as_ref()
            .filter(|_| self.encrypting())
            .and_then(DaveSession::voice_privacy_code)
    }

    pub fn status(&self) -> String {
        match &self.session {
            _ if self.version == 0 => "off".to_owned(),
            Some(session) => format!(
                "{:?}, ready {}, epoch {}, code {}",
                session.status(),
                session.is_ready(),
                session.epoch().map_or(0, |epoch| epoch.as_u64()),
                session.voice_privacy_code().unwrap_or("none"),
            ),
            None => "no session".to_owned(),
        }
    }

    pub fn handle(&mut self, event: Event) -> Vec<Out> {
        match event {
            Event::ClientsConnect(event) => {
                self.users.extend(event.user_ids.iter().map(|user| user.0));
                vec![]
            }
            Event::ClientDisconnect(event) => {
                self.users.remove(&event.user_id.0);
                vec![]
            }
            Event::DavePrepareTransition(event) => {
                tracing::info!(
                    transition_id = event.transition_id,
                    version = event.protocol_version,
                    "DAVE prepares a transition"
                );
                self.pending
                    .insert(event.transition_id, event.protocol_version);
                if event.transition_id == 0 {
                    self.execute(event.transition_id);
                    vec![]
                } else {
                    if event.protocol_version == 0
                        && let Some(session) = self.session.as_mut()
                    {
                        session.set_passthrough_mode(true, Some(120));
                    }
                    vec![self.ready(event.transition_id, event.protocol_version)]
                }
            }
            Event::DaveExecuteTransition(event) => {
                self.execute(event.transition_id);
                tracing::info!(
                    transition_id = event.transition_id,
                    dave = self.status(),
                    "DAVE executed a transition"
                );
                vec![]
            }
            Event::DavePrepareEpoch(event) if event.epoch == 1 => {
                tracing::info!(
                    version = event.protocol_version,
                    "DAVE starts a new group; sending a new key package"
                );
                self.version = event.protocol_version;
                self.reinit()
            }
            Event::DaveMlsExternalSender(event) => {
                if let Some(session) = self.session.as_mut()
                    && let Err(error) = session.set_external_sender(&event.external_sender)
                {
                    tracing::warn!(?error, "could not set the MLS external sender");
                }
                vec![]
            }
            Event::DaveMlsProposals(event) => {
                let operation = match event.operation_type {
                    DaveMlsProposalsOperationType::Append => ProposalsOperationType::APPEND,
                    DaveMlsProposalsOperationType::Revoke => ProposalsOperationType::REVOKE,
                };
                if operation == ProposalsOperationType::APPEND {
                    self.follow(proposals_group(&event.proposals));
                }
                let mut out = vec![];
                let users: Vec<u64> = self.users.iter().copied().collect();
                let result = self.session.as_mut().map(|session| {
                    session.process_proposals(operation, &event.proposals, Some(&users))
                });
                match result {
                    Some(Ok(Some(commit))) => {
                        tracing::info!(
                            welcome = commit.welcome.is_some(),
                            "committing DAVE proposals"
                        );
                        out.push(Out::Binary(Event::from(DaveMlsCommitWelcome {
                            commit: commit.commit,
                            welcome: commit.welcome,
                        })));
                    }
                    Some(Err(error))
                        if self
                            .session
                            .as_ref()
                            .is_some_and(|session| session.status() != SessionStatus::ACTIVE) =>
                    {
                        tracing::info!(?error, "DAVE proposals for a group SelixyYap isn't in yet");
                    }
                    Some(Err(error)) => {
                        tracing::warn!(?error, "could not process MLS proposals");
                    }
                    _ => {}
                }
                out
            }
            Event::DaveMlsAnnounceCommitTransition(event) => {
                self.follow(message_group(&event.commit_message));
                if !self.session.as_ref().is_some_and(|session| {
                    matches!(
                        session.status(),
                        SessionStatus::AWAITING_RESPONSE | SessionStatus::ACTIVE
                    )
                }) {
                    tracing::info!(
                        transition_id = event.transition_id,
                        "a DAVE commit before SelixyYap is in the group; waiting for its welcome"
                    );
                    return vec![];
                }
                let result = self
                    .session
                    .as_mut()
                    .map(|session| session.process_commit(&event.commit_message));
                self.joined(
                    event.transition_id,
                    result.map(|result| result.map_err(|error| format!("{error:?}"))),
                )
            }
            Event::DaveMlsWelcome(event) => {
                let result = self
                    .session
                    .as_mut()
                    .map(|session| session.process_welcome(&event.welcome));
                self.joined(
                    event.transition_id,
                    result.map(|result| result.map_err(|error| format!("{error:?}"))),
                )
            }
            _ => vec![],
        }
    }

    fn follow(&mut self, group: Option<u64>) {
        let Some(group) = group.filter(|&group| group != self.channel_id) else {
            return;
        };
        tracing::info!(
            group,
            guessed = self.channel_id,
            "the stream's DAVE group isn't the one guessed; moving to it"
        );
        self.channel_id = group;
        if let Some(session) = self.session.as_mut()
            && let Err(error) = session.set_channel_id(group)
        {
            tracing::warn!(?error, "could not move to the stream's DAVE group");
        }
    }

    fn joined(&mut self, transition_id: u16, result: Option<Result<(), String>>) -> Vec<Out> {
        if let Some(Ok(())) = result {
            tracing::info!(
                transition_id,
                dave = self.status(),
                "applied a DAVE commit or welcome"
            );
        }
        match result {
            Some(Ok(())) if transition_id != 0 => {
                self.pending.insert(transition_id, self.version);
                vec![self.ready(transition_id, self.version)]
            }
            Some(Err(error)) => {
                tracing::warn!(%error, "MLS commit or welcome failed");
                let mut out = vec![Out::Json(Event::from(DaveMlsInvalidCommitWelcome {
                    transition_id,
                }))];
                out.extend(self.reinit());
                out
            }
            _ => vec![],
        }
    }

    fn ready(&self, transition_id: u16, protocol_version: u16) -> Out {
        Out::Json(Event::from(DaveTransitionReady {
            transition_id,
            protocol_version,
        }))
    }

    fn reinit(&mut self) -> Vec<Out> {
        let Some(version) = NonZeroU16::new(self.version) else {
            if let Some(session) = self.session.as_mut() {
                if let Err(error) = session.reset() {
                    tracing::warn!(?error, "could not reset the DAVE session");
                }
                session.set_passthrough_mode(true, Some(10));
            }
            return vec![];
        };
        let key_package = match self.session.as_mut() {
            Some(session) => session
                .reinit(version, self.user_id, self.channel_id, None)
                .map_err(|error| format!("{error:?}"))
                .and_then(|()| {
                    session
                        .create_key_package()
                        .map_err(|error| format!("{error:?}"))
                }),
            None => DaveSession::new(version, self.user_id, self.channel_id, None)
                .map_err(|error| format!("{error:?}"))
                .and_then(|mut session| {
                    let key_package = session
                        .create_key_package()
                        .map_err(|error| format!("{error:?}"));
                    self.session = Some(session);
                    key_package
                }),
        };
        match key_package {
            Ok(key_package) => vec![Out::Binary(Event::DaveMlsKeyPackage(DaveMlsKeyPackage {
                key_package,
            }))],
            Err(error) => {
                tracing::warn!(%error, "could not start the DAVE session");
                vec![]
            }
        }
    }

    fn execute(&mut self, transition_id: u16) {
        let Some(version) = self.pending.remove(&transition_id) else {
            tracing::warn!(transition_id, "DAVE transition to an unknown id");
            return;
        };
        let old = std::mem::replace(&mut self.version, version);
        if transition_id > 0
            && old == 0
            && version != 0
            && let Some(session) = self.session.as_mut()
        {
            session.set_passthrough_mode(true, None);
            session.set_passthrough_mode(false, Some(10));
        }
    }
}

fn proposals_group(proposals: &[u8]) -> Option<u64> {
    message_group(vector(proposals)?.0)
}

fn message_group(message: &[u8]) -> Option<u64> {
    let (version, rest) = message.split_first_chunk::<2>()?;
    let (format, rest) = rest.split_first_chunk::<2>()?;
    if u16::from_be_bytes(*version) != 1 || u16::from_be_bytes(*format) != 1 {
        return None;
    }
    let (group, _) = vector(rest)?;
    Some(u64::from_be_bytes(group.try_into().ok()?))
}

fn vector(bytes: &[u8]) -> Option<(&[u8], &[u8])> {
    let first = *bytes.first()?;
    let prefix = 1usize << (first >> 6);
    if prefix > 4 || bytes.len() < prefix {
        return None;
    }
    let length = bytes[1..prefix]
        .iter()
        .fold(usize::from(first & 0x3f), |length, &byte| {
            length << 8 | usize::from(byte)
        });
    let rest = &bytes[prefix..];
    (rest.len() >= length).then(|| rest.split_at(length))
}

#[cfg(test)]
mod tests {
    use serenity_voice_model::payload::{DaveExecuteTransition, DavePrepareTransition};

    use super::*;

    #[test]
    fn starts_with_a_key_package_and_passes_through_without_dave() {
        let mut dave = Dave::new(1, 2);
        assert!(dave.start(0).is_empty());
        assert_eq!(
            dave.encrypt(rtp::Codec::Vp8, b"vp8").unwrap(),
            b"vp8",
            "transport encryption only"
        );
        let marked = [&[0u8; 9][..], &[0xfa, 0xfa]].concat();
        assert_eq!(dave.decrypt(2, marked.clone()), Some(marked.clone()));
        let out = dave.start(1);
        assert!(matches!(
            out.as_slice(),
            [Out::Binary(Event::DaveMlsKeyPackage(_))]
        ));
        assert_eq!(dave.encrypt(rtp::Codec::Vp8, b"vp8").unwrap(), b"vp8");
        assert_eq!(dave.decrypt(2, b"plain".to_vec()), Some(b"plain".to_vec()));
        assert_eq!(dave.decrypt(2, marked), None);
    }

    #[test]
    fn reads_the_group_proposals_belong_to() {
        let group = 1_400_000_000_000_000_777u64;
        let message = [&[0, 1, 0, 1, 8][..], &group.to_be_bytes(), &[0; 40]].concat();
        let short = [&[message.len() as u8][..], &message].concat();
        assert_eq!(proposals_group(&short), Some(group));
        let long = [&[0x40, message.len() as u8][..], &message].concat();
        assert_eq!(proposals_group(&long), Some(group));
        assert_eq!(proposals_group(&long[..20]), None, "cut short");
        let welcome = [&[0, 1, 0, 3][..], &message[4..]].concat();
        assert_eq!(
            proposals_group(&[&[welcome.len() as u8][..], &welcome].concat()),
            None
        );
        assert_eq!(message_group(&message), Some(group), "a commit");
    }

    struct Server {
        key: openmls_basic_credential::SignatureKeyPair,
    }

    impl Server {
        fn new() -> Self {
            let key = openmls_basic_credential::SignatureKeyPair::new(
                openmls::prelude::SignatureScheme::ECDSA_SECP256R1_SHA256,
            )
            .unwrap();
            Self { key }
        }

        fn external_sender(&self) -> Vec<u8> {
            use openmls::prelude::{BasicCredential, ExternalSender, tls_codec::Serialize};
            ExternalSender::new(
                self.key.public().to_vec().into(),
                BasicCredential::new(vec![0; 8]).into(),
            )
            .tls_serialize_detached()
            .unwrap()
        }

        fn propose_add(&self, key_package: &[u8], group: u64) -> Vec<u8> {
            use openmls::prelude::{
                ExternalProposal, GroupEpoch, GroupId, KeyPackageIn, ProtocolVersion,
                SenderExtensionIndex,
                tls_codec::{Deserialize, Serialize, VLBytes},
            };
            use openmls_rust_crypto::OpenMlsRustCrypto;
            let provider = OpenMlsRustCrypto::default();
            let key_package = KeyPackageIn::tls_deserialize_exact(key_package)
                .unwrap()
                .validate(
                    openmls::prelude::OpenMlsProvider::crypto(&provider),
                    ProtocolVersion::Mls10,
                )
                .unwrap();
            let message = ExternalProposal::new_add::<OpenMlsRustCrypto>(
                key_package,
                GroupId::from_slice(&group.to_be_bytes()),
                GroupEpoch::from(0),
                &self.key,
                SenderExtensionIndex::new(0),
            )
            .unwrap()
            .tls_serialize_detached()
            .unwrap();
            VLBytes::new(message).tls_serialize_detached().unwrap()
        }
    }

    fn key_package(out: &[Out]) -> Vec<u8> {
        out.iter()
            .find_map(|out| match out {
                Out::Binary(Event::DaveMlsKeyPackage(package)) => Some(package.key_package.clone()),
                _ => None,
            })
            .expect("a key package")
    }

    #[test]
    fn joins_a_stream_group_it_guessed_wrong() {
        use davey::DaveSession;
        let (streamer, viewer, group) = (10, 20, 77);
        let server = Server::new();
        let sender = serenity_voice_model::payload::DaveMlsExternalSender {
            external_sender: server.external_sender(),
        };

        let mut host = DaveSession::new(1.try_into().unwrap(), streamer, group, None).unwrap();
        host.set_external_sender(&sender.external_sender).unwrap();
        host.create_key_package().unwrap();

        let mut dave = Dave::new(viewer, 2);
        dave.recognise(streamer);
        let package = key_package(&dave.start(1));
        dave.handle(Event::from(sender));

        let proposals = server.propose_add(&package, group);
        let commit = host
            .process_proposals(ProposalsOperationType::APPEND, &proposals, None)
            .unwrap()
            .expect("the streamer commits the viewer's addition");
        let out = dave.handle(Event::from(
            serenity_voice_model::payload::DaveMlsProposals {
                operation_type: DaveMlsProposalsOperationType::Append,
                proposals: proposals.clone(),
            },
        ));
        assert_eq!(dave.channel_id, group);
        assert!(
            !out.iter()
                .any(|out| matches!(out, Out::Binary(Event::DaveMlsKeyPackage(_)))),
            "{out:?}"
        );

        let out = dave.handle(Event::from(serenity_voice_model::payload::DaveMlsWelcome {
            transition_id: 4,
            welcome: commit.welcome.expect("a welcome for the viewer"),
        }));
        assert!(
            matches!(out.as_slice(), [Out::Json(Event::DaveTransitionReady(ready))] if ready.transition_id == 4),
            "{out:?}"
        );
        dave.handle(Event::from(
            serenity_voice_model::payload::DaveExecuteTransition { transition_id: 4 },
        ));
        assert!(dave.session.as_ref().unwrap().is_ready());

        host.process_commit(&commit.commit).unwrap();
        assert!(host.is_ready());
        let idr: Vec<u8> = [0x65]
            .into_iter()
            .chain((0..3000u32).map(|index| (index % 251) as u8 + 1))
            .collect();
        let frame = [
            &[0, 0, 0, 1, 0x67, 0x42, 0xc0, 0x1f, 0x8c][..],
            &[0, 0, 0, 1, 0x68, 0xce, 0x3c, 0x80],
            &[0, 0, 0, 1],
            &idr,
        ]
        .concat();
        let sealed = host
            .encrypt(MediaType::VIDEO, Codec::H264, &frame)
            .unwrap()
            .into_owned();
        assert!(sealed.ends_with(&[0xfa, 0xfa]));
        let mut packetizer = rtp::Packetizer::new(9, rtp::Codec::H264);
        let mut assembler = rtp::Assembler::new(rtp::Codec::H264);
        let whole = packetizer
            .packets(&sealed, 0, false)
            .iter()
            .find_map(|packet| assembler.push(&rtp::parse(packet).unwrap()).frame)
            .expect("the frame, reassembled");
        assert_eq!(dave.decrypt(streamer, whole.data), Some(frame));

        let tile: Vec<u8> = (0..2500u32).map(|index| (index % 251) as u8).collect();
        let frame = [
            &[0x12, 0][..],
            &[1 << 3 | 2, 11],
            &[7; 11],
            &[6 << 3 | 2, 0xc4, 0x13],
            &tile,
        ]
        .concat();
        let sealed = host
            .encrypt(MediaType::VIDEO, Codec::AV1, &frame)
            .unwrap()
            .into_owned();
        let mut packetizer = rtp::Packetizer::new(9, rtp::Codec::Av1);
        let mut assembler = rtp::Assembler::new(rtp::Codec::Av1);
        let whole = packetizer
            .packets(&sealed, 3000, true)
            .iter()
            .find_map(|packet| assembler.push(&rtp::parse(packet).unwrap()).frame)
            .expect("the frame, reassembled");
        let opened = dave.decrypt(streamer, whole.data).expect("decrypted");
        assert_eq!(rtp::obu_elements(&opened), rtp::obu_elements(&frame));
    }

    #[test]
    fn waits_for_its_welcome_past_a_commit() {
        use davey::DaveSession;
        let (friend, me, channel) = (10, 20, 77);
        let server = Server::new();
        let sender = serenity_voice_model::payload::DaveMlsExternalSender {
            external_sender: server.external_sender(),
        };
        let mut other = DaveSession::new(1.try_into().unwrap(), friend, channel, None).unwrap();
        other.set_external_sender(&sender.external_sender).unwrap();
        other.create_key_package().unwrap();

        let mut dave = Dave::new(me, channel);
        dave.recognise(friend);
        let package = key_package(&dave.start(1));
        dave.handle(Event::from(sender));
        let commit = other
            .process_proposals(
                ProposalsOperationType::APPEND,
                &server.propose_add(&package, channel),
                None,
            )
            .unwrap()
            .expect("the friend commits SelixyYap's addition");

        let out = dave.handle(Event::from(
            serenity_voice_model::payload::DaveMlsAnnounceCommitTransition {
                transition_id: 3,
                commit_message: commit.commit.clone(),
            },
        ));
        assert!(out.is_empty(), "no refusal, no new key package: {out:?}");
        let out = dave.handle(Event::from(serenity_voice_model::payload::DaveMlsWelcome {
            transition_id: 3,
            welcome: commit.welcome.expect("a welcome for SelixyYap"),
        }));
        assert!(
            matches!(out.as_slice(), [Out::Json(Event::DaveTransitionReady(ready))] if ready.transition_id == 3),
            "{out:?}"
        );
        dave.handle(Event::from(DaveExecuteTransition { transition_id: 3 }));
        other.process_commit(&commit.commit).unwrap();

        let sealed = other.encrypt_opus(b"friend's voice").unwrap().into_owned();
        assert_eq!(
            dave.decrypt_opus(friend, sealed),
            Some(b"friend's voice".to_vec())
        );
        assert_eq!(
            dave.decrypt_opus(friend, b"the server's voice".to_vec()),
            None,
            "an unencrypted frame in an encrypted call"
        );
        let sealed = dave.encrypt_opus(b"my voice").unwrap();
        assert!(sealed.ends_with(&[0xfa, 0xfa]), "end-to-end encrypted");
        assert_eq!(
            other.decrypt(me, MediaType::AUDIO, &sealed).unwrap(),
            b"my voice"
        );
    }

    #[test]
    fn moves_to_the_proposed_group_keeping_its_key_package() {
        let mut dave = Dave::new(1, 2);
        dave.start(1);
        dave.handle(Event::from(
            serenity_voice_model::payload::DaveMlsExternalSender {
                external_sender: Server::new().external_sender(),
            },
        ));
        let message = [&[0, 1, 0, 1, 8][..], &77u64.to_be_bytes(), &[0; 40]].concat();
        let out = dave.handle(Event::from(
            serenity_voice_model::payload::DaveMlsProposals {
                operation_type: DaveMlsProposalsOperationType::Append,
                proposals: [&[message.len() as u8][..], &message].concat(),
            },
        ));
        let session = dave.session.as_ref().unwrap();
        assert_eq!(session.channel_id(), 77);
        assert!(
            session.group().is_some(),
            "a pending group under the new id"
        );
        assert!(out.is_empty(), "no new key package: {out:?}");
    }

    #[test]
    fn follows_the_group_a_commit_names() {
        let mut dave = Dave::new(1, 2);
        dave.start(1);
        let commit = [&[0, 1, 0, 1, 8][..], &77u64.to_be_bytes(), &[0; 40]].concat();
        dave.handle(Event::from(
            serenity_voice_model::payload::DaveMlsAnnounceCommitTransition {
                transition_id: 3,
                commit_message: commit,
            },
        ));
        assert_eq!(dave.session.as_ref().unwrap().channel_id(), 77);
    }

    #[test]
    fn answers_transitions() {
        let mut dave = Dave::new(1, 2);
        dave.start(1);
        let out = dave.handle(Event::from(DavePrepareTransition {
            protocol_version: 0,
            transition_id: 5,
        }));
        assert!(
            matches!(out.as_slice(), [Out::Json(Event::DaveTransitionReady(ready))] if ready.transition_id == 5)
        );
        dave.handle(Event::from(DaveExecuteTransition { transition_id: 5 }));
        assert_eq!(dave.version, 0);
    }
}
