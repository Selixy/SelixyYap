use std::fmt::Write as _;

use aes_gcm::{Aes256Gcm, KeyInit, aead::AeadInPlace};
use anyhow::{Result, anyhow, bail};
use chacha20poly1305::XChaCha20Poly1305;

pub const OPUS: u8 = 120;
pub const H264: u8 = 101;
pub const H264_RTX: u8 = 102;
pub const VP8: u8 = 105;
pub const VP8_RTX: u8 = 106;
pub const H265: u8 = 103;
pub const H265_RTX: u8 = 104;
pub const AV1: u8 = 107;
pub const AV1_RTX: u8 = 108;

#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Codec {
    Vp8,
    H264,
    H265,
    Av1,
}

impl Codec {
    pub fn from_payload_type(payload_type: u8) -> Option<Self> {
        match payload_type {
            VP8 => Some(Self::Vp8),
            H264 => Some(Self::H264),
            H265 => Some(Self::H265),
            AV1 => Some(Self::Av1),
            _ => None,
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "VP8" => Some(Self::Vp8),
            "H264" => Some(Self::H264),
            "H265" => Some(Self::H265),
            "AV1" => Some(Self::Av1),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Vp8 => "VP8",
            Self::H264 => "H264",
            Self::H265 => "H265",
            Self::Av1 => "AV1",
        }
    }

    pub fn payload_types(self) -> (u8, u8) {
        match self {
            Self::Vp8 => (VP8, VP8_RTX),
            Self::H264 => (H264, H264_RTX),
            Self::H265 => (H265, H265_RTX),
            Self::Av1 => (AV1, AV1_RTX),
        }
    }
}

const CHUNK: usize = 1100;
const HEADER: usize = 12;
pub const STREAM_RID: &str = "100";
const TRANSPORT_SEQUENCE: u8 = 5;
const CONTENT_TYPE: u8 = 7;
const RID: u8 = 11;
const REPAIRED_RID: u8 = 12;
const VIDEO_ORIENTATION: u8 = 4;
const EXTENSIONS: usize = 4 + 12;

pub fn opus_packet(ssrc: u32, sequence: u16, timestamp: u32, marker: bool, opus: &[u8]) -> Vec<u8> {
    let mut packet = Vec::with_capacity(HEADER + opus.len() + 20);
    packet.extend_from_slice(&[0x80, u8::from(marker) << 7 | OPUS]);
    packet.extend_from_slice(&sequence.to_be_bytes());
    packet.extend_from_slice(&timestamp.to_be_bytes());
    packet.extend_from_slice(&ssrc.to_be_bytes());
    packet.extend_from_slice(opus);
    packet
}

pub struct Packetizer {
    ssrc: u32,
    codec: Codec,
    sequence: u16,
    rtx_sequence: u16,
    transport: u16,
    picture: u16,
}

impl Packetizer {
    pub fn new(ssrc: u32, codec: Codec) -> Self {
        Self {
            ssrc,
            codec,
            sequence: rand::random(),
            rtx_sequence: rand::random(),
            transport: 1,
            picture: rand::random::<u16>() & 0x7fff,
        }
    }

    pub fn set_codec(&mut self, codec: Codec) {
        self.codec = codec;
    }

    pub fn packets(&mut self, frame: &[u8], timestamp: u32, keyframe: bool) -> Vec<Vec<u8>> {
        let payloads = match self.codec {
            Codec::Vp8 => self.vp8_payloads(frame),
            Codec::H264 => h264_payloads(frame),
            Codec::H265 => h265_payloads(frame),
            Codec::Av1 => av1_payloads(frame, keyframe),
        };
        let count = payloads.len();
        let payload_type = self.codec.payload_types().0;
        payloads
            .into_iter()
            .enumerate()
            .map(|(index, payload)| {
                let packet = self.header(
                    payload_type,
                    index + 1 == count,
                    self.sequence,
                    timestamp,
                    self.ssrc,
                    RID,
                    &payload,
                );
                self.sequence = self.sequence.wrapping_add(1);
                packet
            })
            .collect()
    }

    pub fn retransmit(&mut self, original: &[u8], rtx_ssrc: u32) -> Option<Vec<u8>> {
        let sent = parse(original)?;
        let codec = Codec::from_payload_type(sent.payload_type)?;
        let rtx_payload_type = codec.payload_types().1;
        if sent.ssrc != self.ssrc {
            return None;
        }
        let payload = [&sent.sequence.to_be_bytes()[..], sent.payload].concat();
        let packet = self.header(
            rtx_payload_type,
            sent.marker,
            self.rtx_sequence,
            sent.timestamp,
            rtx_ssrc,
            REPAIRED_RID,
            &payload,
        );
        self.rtx_sequence = self.rtx_sequence.wrapping_add(1);
        Some(packet)
    }

    #[expect(clippy::too_many_arguments, reason = "each is a field of the header")]
    fn header(
        &mut self,
        payload_type: u8,
        marker: bool,
        sequence: u16,
        timestamp: u32,
        ssrc: u32,
        rid: u8,
        payload: &[u8],
    ) -> Vec<u8> {
        let mut packet = Vec::with_capacity(HEADER + EXTENSIONS + payload.len() + 20);
        packet.extend_from_slice(&[0x90, u8::from(marker) << 7 | payload_type]);
        packet.extend_from_slice(&sequence.to_be_bytes());
        packet.extend_from_slice(&timestamp.to_be_bytes());
        packet.extend_from_slice(&ssrc.to_be_bytes());
        packet.extend_from_slice(&[0xbe, 0xde, 0, ((EXTENSIONS - 4) / 4) as u8]);
        let mut extension = |id: u8, value: &[u8]| {
            packet.push(id << 4 | (value.len() - 1) as u8);
            packet.extend_from_slice(value);
        };
        extension(TRANSPORT_SEQUENCE, &self.transport.to_be_bytes());
        extension(CONTENT_TYPE, &[1]);
        extension(rid, STREAM_RID.as_bytes());
        packet.resize(HEADER + EXTENSIONS, 0);
        packet.extend_from_slice(payload);
        self.transport = self.transport.wrapping_add(1);
        packet
    }

    fn vp8_payloads(&mut self, frame: &[u8]) -> Vec<Vec<u8>> {
        let payloads = frame
            .chunks(CHUNK)
            .enumerate()
            .map(|(index, chunk)| {
                let start = if index == 0 { 0x10 } else { 0 };
                let mut payload = vec![0x80 | start, 0x80];
                payload.extend_from_slice(&(0x8000 | self.picture).to_be_bytes());
                payload.extend_from_slice(chunk);
                payload
            })
            .collect();
        self.picture = (self.picture + 1) & 0x7fff;
        payloads
    }
}

fn h264_payloads(frame: &[u8]) -> Vec<Vec<u8>> {
    let mut payloads = vec![];
    for unit in nal_units(frame) {
        let Some((&header, body)) = unit.split_first() else {
            continue;
        };
        if unit.len() <= CHUNK {
            payloads.push(unit.to_vec());
            continue;
        }
        let chunks: Vec<&[u8]> = body.chunks(CHUNK - 2).collect();
        let last = chunks.len() - 1;
        for (index, chunk) in chunks.into_iter().enumerate() {
            let mut fragment = header & 0x1f;
            if index == 0 {
                fragment |= 0x80;
            }
            if index == last {
                fragment |= 0x40;
            }
            let mut payload = vec![(header & 0xe0) | 28, fragment];
            payload.extend_from_slice(chunk);
            payloads.push(payload);
        }
    }
    payloads
}

fn h265_payloads(frame: &[u8]) -> Vec<Vec<u8>> {
    let mut payloads = vec![];
    for unit in nal_units(frame) {
        if unit.len() <= CHUNK {
            payloads.push(unit.to_vec());
            continue;
        }
        let ([first, second], body) = (unit.first_chunk().copied().unwrap_or_default(), &unit[2..]);
        let kind = (first >> 1) & 0x3f;
        let chunks: Vec<&[u8]> = body.chunks(CHUNK - 3).collect();
        let last = chunks.len() - 1;
        for (index, chunk) in chunks.into_iter().enumerate() {
            let mut fragment = kind;
            if index == 0 {
                fragment |= 0x80;
            }
            if index == last {
                fragment |= 0x40;
            }
            let mut payload = vec![(first & 0x81) | (49 << 1), second, fragment];
            payload.extend_from_slice(chunk);
            payloads.push(payload);
        }
    }
    payloads
}

const OBU_SEQUENCE_HEADER: u8 = 1;
const OBU_TEMPORAL_DELIMITER: u8 = 2;
const OBU_TILE_LIST: u8 = 8;
const OBU_PADDING: u8 = 15;
const OBU_EXTENSION: u8 = 0x04;
const OBU_HAS_SIZE: u8 = 0x02;

pub fn obu_elements(frame: &[u8]) -> Option<Vec<Vec<u8>>> {
    let mut elements = vec![];
    let mut rest = frame;
    while let Some(&header) = rest.first() {
        if header & 0x81 != 0 {
            return None;
        }
        let header_size = if header & OBU_EXTENSION != 0 { 2 } else { 1 };
        let headers = rest.get(..header_size)?;
        if headers
            .get(1)
            .is_some_and(|extension| extension & 0x07 != 0)
        {
            return None;
        }
        rest = &rest[header_size..];
        let payload_size = if header & OBU_HAS_SIZE != 0 {
            let (size, used) = read_leb128(rest)?;
            rest = &rest[used..];
            size
        } else {
            rest.len()
        };
        let payload = rest.get(..payload_size)?;
        rest = &rest[payload_size..];
        if matches!(
            (header >> 3) & 0x0f,
            OBU_TEMPORAL_DELIMITER | OBU_TILE_LIST | OBU_PADDING
        ) {
            continue;
        }
        let mut element = Vec::with_capacity(header_size + payload.len());
        element.push(header & !OBU_HAS_SIZE);
        element.extend_from_slice(&headers[1..]);
        element.extend_from_slice(payload);
        elements.push(element);
    }
    Some(elements)
}

fn av1_payloads(frame: &[u8], keyframe: bool) -> Vec<Vec<u8>> {
    let elements = (frame.len() <= MAX_FRAME)
        .then(|| obu_elements(frame))
        .flatten();
    let Some(elements) = elements else {
        tracing::warn!(size = frame.len(), "a malformed AV1 frame");
        return vec![];
    };
    let mut packets: Vec<(Vec<&[u8]>, bool, bool)> = vec![];
    let mut pieces: Vec<&[u8]> = vec![];
    let (mut used, mut continues) = (1, false);
    let mut packet_layer = None;
    for element in &elements {
        let layer = (element[0] & OBU_EXTENSION != 0).then(|| element[1] & 0xf8);
        if layer.is_some() && packet_layer.is_some() && layer != packet_layer {
            packets.push((std::mem::take(&mut pieces), continues, false));
            (used, continues, packet_layer) = (1, false, None);
        }
        packet_layer = packet_layer.or(layer);
        let mut rest = element.as_slice();
        loop {
            if CHUNK.saturating_sub(used) < 3 {
                packets.push((std::mem::take(&mut pieces), continues, false));
                (used, continues, packet_layer) = (1, false, layer);
            }
            let take = rest.len().min(CHUNK - used - 2);
            pieces.push(&rest[..take]);
            used += leb128_size(take) + take;
            rest = &rest[take..];
            if rest.is_empty() {
                break;
            }
            packets.push((std::mem::take(&mut pieces), continues, true));
            (used, continues, packet_layer) = (1, true, layer);
        }
    }
    if !pieces.is_empty() {
        packets.push((pieces, continues, false));
    }
    let starts_sequence = keyframe
        && elements
            .first()
            .is_some_and(|element| (element[0] >> 3) & 0x0f == OBU_SEQUENCE_HEADER);
    packets
        .into_iter()
        .enumerate()
        .map(|(index, (pieces, continues, carries_on))| {
            let count = if pieces.len() <= 3 { pieces.len() } else { 0 };
            let mut header = (count as u8) << 4;
            if continues {
                header |= 0x80;
            }
            if carries_on {
                header |= 0x40;
            }
            if index == 0 && starts_sequence {
                header |= 0x08;
            }
            let mut payload = vec![header];
            for (at, piece) in pieces.iter().enumerate() {
                if count == 0 || at + 1 < count {
                    write_leb128(piece.len(), &mut payload);
                }
                payload.extend_from_slice(piece);
            }
            payload
        })
        .collect()
}

fn read_leb128(bytes: &[u8]) -> Option<(usize, usize)> {
    let mut value = 0u64;
    for (index, &byte) in bytes.iter().enumerate().take(8) {
        value |= u64::from(byte & 0x7f) << (7 * index);
        if byte & 0x80 == 0 {
            return Some((usize::try_from(value).ok()?, index + 1));
        }
    }
    None
}

fn write_leb128(mut value: usize, out: &mut Vec<u8>) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            return;
        }
        out.push(byte | 0x80);
    }
}

fn leb128_size(value: usize) -> usize {
    (usize::BITS - value.max(1).leading_zeros()).div_ceil(7) as usize
}

pub fn nal_units(frame: &[u8]) -> Vec<&[u8]> {
    let mut starts = vec![];
    let mut at = 0;
    while at + 3 <= frame.len() {
        if frame[at..at + 3] == [0, 0, 1] {
            let code = if at > 0 && frame[at - 1] == 0 {
                at - 1
            } else {
                at
            };
            starts.push((code, at + 3));
            at += 3;
        } else {
            at += 1;
        }
    }
    starts
        .iter()
        .enumerate()
        .map(|(index, &(_, start))| {
            let end = starts.get(index + 1).map_or(frame.len(), |&(code, _)| code);
            &frame[start..end.max(start)]
        })
        .filter(|unit| !unit.is_empty())
        .collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Orientation {
    pub turns: u8,
    pub flip: bool,
}

impl Orientation {
    pub fn from_cvo(byte: u8) -> Self {
        Self {
            turns: byte & 0x03,
            flip: byte & 0x04 != 0,
        }
    }
}

fn orientation(profile: u16, mut elements: &[u8]) -> Option<Orientation> {
    let two_byte = profile & 0xfff0 == 0x1000;
    if profile != 0xbede && !two_byte {
        return None;
    }
    while let Some((&first, rest)) = elements.split_first() {
        if first == 0 {
            elements = rest;
            continue;
        }
        let (id, length, rest) = if two_byte {
            let (&length, rest) = rest.split_first()?;
            (first, usize::from(length), rest)
        } else if first >> 4 == 15 {
            return None;
        } else {
            (first >> 4, usize::from(first & 0x0f) + 1, rest)
        };
        let value = rest.get(..length)?;
        if id == VIDEO_ORIENTATION
            && let Some(&byte) = value.first()
        {
            return Some(Orientation::from_cvo(byte));
        }
        elements = &rest[length..];
    }
    None
}

#[derive(Debug)]
pub struct Packet<'a> {
    pub payload_type: u8,
    pub marker: bool,
    pub sequence: u16,
    pub timestamp: u32,
    pub ssrc: u32,
    pub payload: &'a [u8],
    pub orientation: Option<Orientation>,
}

pub fn parse(packet: &[u8]) -> Option<Packet<'_>> {
    let first = *packet.first()?;
    if first >> 6 != 2 || packet.len() < HEADER {
        return None;
    }
    let mut start = HEADER + usize::from(first & 0x0f) * 4;
    let mut turned = None;
    if first & 0x10 != 0 {
        let profile = u16::from_be_bytes([*packet.get(start)?, *packet.get(start + 1)?]);
        let words = u16::from_be_bytes([*packet.get(start + 2)?, *packet.get(start + 3)?]);
        let elements = packet.get(start + 4..start + 4 + usize::from(words) * 4)?;
        turned = orientation(profile, elements);
        start += 4 + usize::from(words) * 4;
    }
    let padding = if first & 0x20 != 0 {
        usize::from(*packet.last()?)
    } else {
        0
    };
    let end = packet.len().checked_sub(padding)?;
    Some(Packet {
        payload_type: packet[1] & 0x7f,
        marker: packet[1] & 0x80 != 0,
        sequence: u16::from_be_bytes([packet[2], packet[3]]),
        timestamp: u32::from_be_bytes([packet[4], packet[5], packet[6], packet[7]]),
        ssrc: u32::from_be_bytes([packet[8], packet[9], packet[10], packet[11]]),
        payload: packet.get(start..end)?,
        orientation: turned,
    })
}

#[derive(Debug, PartialEq, Eq)]
pub struct Assembled {
    pub data: Vec<u8>,
    pub keyframe: bool,
    pub timestamp: u32,
}

const MAX_FRAME: usize = 8 << 20;

pub struct Assembler {
    codec: Codec,
    frame: Vec<u8>,
    timestamp: Option<u32>,
    expected: Option<u16>,
    damaged: bool,
    keyframe: bool,
    waiting: bool,
    obu: Vec<u8>,
    obu_open: bool,
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Pushed {
    pub frame: Option<Assembled>,
    pub lost: bool,
}

impl Assembler {
    pub fn new(codec: Codec) -> Self {
        Self {
            codec,
            frame: vec![],
            timestamp: None,
            expected: None,
            damaged: false,
            keyframe: false,
            waiting: true,
            obu: vec![],
            obu_open: false,
        }
    }

    pub fn codec(&self) -> Codec {
        self.codec
    }

    pub fn wait_for_keyframe(&mut self) {
        self.waiting = true;
    }

    pub fn push(&mut self, packet: &Packet<'_>) -> Pushed {
        let gap = self
            .expected
            .is_some_and(|expected| expected != packet.sequence);
        if packet.payload.is_empty() {
            if !gap {
                self.expected = Some(packet.sequence.wrapping_add(1));
            }
            return Pushed::default();
        }
        self.expected = Some(packet.sequence.wrapping_add(1));
        let mut lost = false;
        if self.timestamp != Some(packet.timestamp) {
            lost = !self.frame.is_empty() || !self.obu.is_empty();
            self.frame.clear();
            self.obu.clear();
            self.obu_open = false;
            self.timestamp = Some(packet.timestamp);
            self.damaged = gap;
            self.keyframe = false;
        } else {
            self.damaged |= gap;
        }
        let first = self.frame.is_empty();
        match self.codec {
            Codec::Vp8 => self.vp8(packet.payload, first),
            Codec::H264 => self.h264(packet.payload),
            Codec::H265 => self.h265(packet.payload),
            Codec::Av1 => self.av1(packet.payload),
        }
        if self.frame.len() + self.obu.len() > MAX_FRAME {
            self.frame = Vec::new();
            self.obu = Vec::new();
            self.damaged = true;
        }
        if !packet.marker {
            return Pushed { frame: None, lost };
        }
        if self.codec == Codec::Av1 {
            self.damaged |= std::mem::take(&mut self.obu_open);
            self.write_obu(false);
        }
        let data = std::mem::take(&mut self.frame);
        self.timestamp = None;
        if self.damaged || data.is_empty() {
            self.waiting = true;
            return Pushed {
                frame: None,
                lost: true,
            };
        }
        if self.waiting && !self.keyframe {
            return Pushed {
                frame: None,
                lost: true,
            };
        }
        self.waiting = false;
        Pushed {
            frame: Some(Assembled {
                data,
                keyframe: self.keyframe,
                timestamp: packet.timestamp,
            }),
            lost,
        }
    }

    fn vp8(&mut self, payload: &[u8], first: bool) {
        let Some(&descriptor) = payload.first() else {
            self.damaged = true;
            return;
        };
        let mut at = 1;
        if descriptor & 0x80 != 0 {
            let Some(&extended) = payload.get(1) else {
                self.damaged = true;
                return;
            };
            at = 2;
            if extended & 0x80 != 0 {
                at += if payload.get(2).is_some_and(|byte| byte & 0x80 != 0) {
                    2
                } else {
                    1
                };
            }
            if extended & 0x40 != 0 {
                at += 1;
            }
            if extended & 0x30 != 0 {
                at += 1;
            }
        }
        let start = descriptor & 0x10 != 0 && descriptor & 0x07 == 0;
        if first != start {
            self.damaged = true;
        }
        let Some(data) = payload.get(at..) else {
            self.damaged = true;
            return;
        };
        if first {
            self.keyframe = data.first().is_some_and(|tag| tag & 1 == 0);
        }
        self.frame.extend_from_slice(data);
    }

    fn av1(&mut self, payload: &[u8]) {
        let Some((&header, mut rest)) = payload.split_first() else {
            self.damaged = true;
            return;
        };
        let (continues, carries_on) = (header & 0x80 != 0, header & 0x40 != 0);
        let count = usize::from((header >> 4) & 0x03);
        self.keyframe |= header & 0x08 != 0;
        if continues != self.obu_open {
            self.damaged = true;
            self.obu.clear();
            if continues {
                return;
            }
        }
        let mut index = 0;
        while !rest.is_empty() {
            index += 1;
            let size = if index == count {
                rest.len()
            } else {
                let Some((size, used)) = read_leb128(rest) else {
                    self.damaged = true;
                    return;
                };
                rest = &rest[used..];
                size
            };
            let Some(element) = rest.get(..size) else {
                self.damaged = true;
                return;
            };
            rest = &rest[size..];
            if !(index == 1 && continues) {
                self.write_obu(true);
            }
            self.obu.extend_from_slice(element);
        }
        self.obu_open = carries_on;
    }

    fn write_obu(&mut self, sized: bool) {
        let Some(&header) = self.obu.first() else {
            return;
        };
        let header_size = if header & OBU_EXTENSION != 0 { 2 } else { 1 };
        let Some(extension) = self.obu.get(1..header_size) else {
            self.damaged = true;
            self.obu.clear();
            return;
        };
        if sized {
            self.frame.push(header | OBU_HAS_SIZE);
            self.frame.extend_from_slice(extension);
            write_leb128(self.obu.len() - header_size, &mut self.frame);
        } else {
            self.frame.push(header & !OBU_HAS_SIZE);
            self.frame.extend_from_slice(extension);
        }
        self.frame.extend_from_slice(&self.obu[header_size..]);
        self.obu.clear();
    }

    fn h265(&mut self, payload: &[u8]) {
        let [first, second] = match payload.first_chunk() {
            Some(header) => *header,
            None => {
                self.damaged = true;
                return;
            }
        };
        let random_access = |kind: u8| (16..=21).contains(&kind);
        let unit = |frame: &mut Vec<u8>, keyframe: &mut bool, nal: &[u8]| {
            *keyframe |= nal
                .first()
                .is_some_and(|header| random_access((header >> 1) & 0x3f));
            frame.extend_from_slice(&[0, 0, 0, 1]);
            frame.extend_from_slice(nal);
        };
        match (first >> 1) & 0x3f {
            0..=47 => unit(&mut self.frame, &mut self.keyframe, payload),
            48 => {
                let mut rest = &payload[2..];
                while rest.len() >= 2 {
                    let size = usize::from(u16::from_be_bytes([rest[0], rest[1]]));
                    let Some(nal) = rest.get(2..2 + size) else {
                        self.damaged = true;
                        return;
                    };
                    unit(&mut self.frame, &mut self.keyframe, nal);
                    rest = &rest[2 + size..];
                }
            }
            49 => {
                let Some(&fragment) = payload.get(2) else {
                    self.damaged = true;
                    return;
                };
                if fragment & 0x80 != 0 {
                    let kind = fragment & 0x3f;
                    self.keyframe |= random_access(kind);
                    let header = (first & 0x81) | (kind << 1);
                    self.frame.extend_from_slice(&[0, 0, 0, 1, header, second]);
                } else if self.frame.is_empty() {
                    self.damaged = true;
                }
                self.frame.extend_from_slice(&payload[3..]);
            }
            _ => {}
        }
    }

    fn h264(&mut self, payload: &[u8]) {
        let Some(&indicator) = payload.first() else {
            self.damaged = true;
            return;
        };
        let unit = |frame: &mut Vec<u8>, keyframe: &mut bool, nal: &[u8]| {
            *keyframe |= nal.first().is_some_and(|header| header & 0x1f == 5);
            frame.extend_from_slice(&[0, 0, 0, 1]);
            frame.extend_from_slice(nal);
        };
        match indicator & 0x1f {
            1..=23 => unit(&mut self.frame, &mut self.keyframe, payload),
            24 => {
                let mut rest = &payload[1..];
                while rest.len() >= 2 {
                    let size = usize::from(u16::from_be_bytes([rest[0], rest[1]]));
                    let Some(nal) = rest.get(2..2 + size) else {
                        self.damaged = true;
                        return;
                    };
                    unit(&mut self.frame, &mut self.keyframe, nal);
                    rest = &rest[2 + size..];
                }
            }
            28 => {
                let Some(&header) = payload.get(1) else {
                    self.damaged = true;
                    return;
                };
                let data = &payload[2..];
                if header & 0x80 != 0 {
                    let nal_header = (indicator & 0xe0) | (header & 0x1f);
                    self.keyframe |= header & 0x1f == 5;
                    self.frame.extend_from_slice(&[0, 0, 0, 1, nal_header]);
                } else if self.frame.is_empty() {
                    self.damaged = true;
                }
                self.frame.extend_from_slice(data);
            }
            _ => {}
        }
    }
}

pub fn picture_loss(sender: u32, media: u32) -> Vec<u8> {
    let mut packet = vec![0x81, 206, 0, 2];
    packet.extend_from_slice(&sender.to_be_bytes());
    packet.extend_from_slice(&media.to_be_bytes());
    packet
}

pub fn sender_report(
    ssrc: u32,
    now: std::time::SystemTime,
    timestamp: u32,
    packets: u32,
    octets: u32,
) -> Vec<u8> {
    const NTP_UNIX: u64 = 2_208_988_800;
    let since = now
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let seconds = (since.as_secs() + NTP_UNIX) as u32;
    let fraction = ((u64::from(since.subsec_nanos()) << 32) / 1_000_000_000) as u32;
    let mut packet = vec![0x80, 200, 0, 6];
    for word in [ssrc, seconds, fraction, timestamp, packets, octets] {
        packet.extend_from_slice(&word.to_be_bytes());
    }
    packet
}

pub fn rtp_clear_len(packet: &[u8]) -> Option<usize> {
    let first = *packet.first()?;
    let csrcs = usize::from(first & 0x0f) * 4;
    let extension = if first & 0x10 != 0 { 4 } else { 0 };
    let clear = HEADER + csrcs + extension;
    (packet.len() >= clear).then_some(clear)
}

pub const RTCP_CLEAR: usize = 8;

enum Cipher {
    Aes(Box<Aes256Gcm>),
    XChaCha(XChaCha20Poly1305),
}

pub struct Transport {
    cipher: Cipher,
    counter: u32,
}

const TAG: usize = 16;

impl Transport {
    pub const MODES: [&str; 2] = ["aead_aes256_gcm_rtpsize", "aead_xchacha20_poly1305_rtpsize"];

    pub fn new(mode: &str, key: &[u8]) -> Result<Self> {
        let cipher = match mode {
            "aead_aes256_gcm_rtpsize" => Cipher::Aes(Box::new(
                Aes256Gcm::new_from_slice(key)
                    .map_err(|_| anyhow!("the stream key isn't 32 bytes"))?,
            )),
            "aead_xchacha20_poly1305_rtpsize" => Cipher::XChaCha(
                XChaCha20Poly1305::new_from_slice(key)
                    .map_err(|_| anyhow!("the stream key isn't 32 bytes"))?,
            ),
            _ => bail!("Discord chose an encryption mode SelixyYap doesn't know: {mode}"),
        };
        Ok(Self {
            cipher,
            counter: rand::random(),
        })
    }

    pub fn seal(&mut self, packet: &mut Vec<u8>, clear: usize) -> Result<()> {
        let counter = self.counter.to_be_bytes();
        self.counter = self.counter.wrapping_add(1);
        let (header, body) = packet.split_at_mut(clear);
        let tag = match &self.cipher {
            Cipher::Aes(cipher) => {
                let mut nonce = aes_gcm::Nonce::default();
                nonce[..4].copy_from_slice(&counter);
                cipher
                    .encrypt_in_place_detached(&nonce, header, body)
                    .map(|tag| tag.to_vec())
            }
            Cipher::XChaCha(cipher) => {
                let mut nonce = chacha20poly1305::XNonce::default();
                nonce[..4].copy_from_slice(&counter);
                cipher
                    .encrypt_in_place_detached(&nonce, header, body)
                    .map(|tag| tag.to_vec())
            }
        }
        .map_err(|_| anyhow!("could not encrypt a stream packet"))?;
        packet.extend_from_slice(&tag);
        packet.extend_from_slice(&counter);
        Ok(())
    }

    pub fn open(&self, packet: &[u8], clear: usize) -> Option<Vec<u8>> {
        if packet.len() < clear + TAG + 4 {
            return None;
        }
        let (rest, counter) = packet.split_at(packet.len() - 4);
        let (sealed, tag) = rest.split_at(rest.len() - TAG);
        let (header, body) = sealed.split_at(clear);
        let mut plain = body.to_vec();
        let opened = match &self.cipher {
            Cipher::Aes(cipher) => {
                let mut nonce = aes_gcm::Nonce::default();
                nonce[..4].copy_from_slice(counter);
                cipher.decrypt_in_place_detached(&nonce, header, &mut plain, tag.into())
            }
            Cipher::XChaCha(cipher) => {
                let mut nonce = chacha20poly1305::XNonce::default();
                nonce[..4].copy_from_slice(counter);
                cipher.decrypt_in_place_detached(&nonce, header, &mut plain, tag.into())
            }
        };
        opened.ok()?;
        let mut whole = header.to_vec();
        whole.extend_from_slice(&plain);
        Some(whole)
    }
}

pub fn wants_keyframe(mut rtcp: &[u8]) -> bool {
    while rtcp.len() >= 4 {
        let format = rtcp[0] & 0x1f;
        let kind = rtcp[1];
        if kind == 206 && (format == 1 || format == 4) {
            return true;
        }
        let length = (usize::from(u16::from_be_bytes([rtcp[2], rtcp[3]])) + 1) * 4;
        rtcp = rtcp.get(length..).unwrap_or_default();
    }
    false
}

pub fn rtcp_kinds(mut rtcp: &[u8]) -> Vec<(String, String)> {
    let mut kinds = vec![];
    while rtcp.len() >= 4 {
        let (kind, format) = (rtcp[1], rtcp[0] & 0x1f);
        let length = (usize::from(u16::from_be_bytes([rtcp[2], rtcp[3]])) + 1) * 4;
        let packet = &rtcp[..length.min(rtcp.len())];
        kinds.push((
            format!("{kind}/{format}"),
            describe_rtcp(kind, format, packet),
        ));
        rtcp = rtcp.get(length..).unwrap_or_default();
    }
    kinds
}

fn describe_rtcp(kind: u8, format: u8, packet: &[u8]) -> String {
    let word = |at: usize| {
        packet
            .get(at..at + 4)
            .map(|bytes| u32::from_be_bytes(bytes.try_into().unwrap_or_default()))
    };
    match (kind, format) {
        (200 | 201, _) => {
            let first = if kind == 200 { 28 } else { 8 };
            let blocks = (0..usize::from(format))
                .filter_map(|block| {
                    let at = first + block * 24;
                    let lost = word(at + 4)?;
                    Some(format!(
                        "ssrc {} lost {}/256 total {} highest {} jitter {} lsr {} dlsr {}",
                        word(at)?,
                        lost >> 24,
                        lost & 0x00ff_ffff,
                        word(at + 8)?,
                        word(at + 12)?,
                        word(at + 16)?,
                        word(at + 20)?
                    ))
                })
                .collect::<Vec<_>>()
                .join("; ");
            format!("from {}: {blocks}", word(4).unwrap_or_default())
        }
        (206, 15) => remb(packet)
            .map(|(bitrate, ssrcs)| format!("{bitrate} bit/s for {ssrcs:?}"))
            .unwrap_or_default(),
        (204, _) => {
            let mut shown = format!("subtype {format}: ");
            for byte in packet.iter().take(40) {
                let _ = write!(shown, "{byte:02x}");
            }
            shown
        }
        _ => String::new(),
    }
}

fn remb(packet: &[u8]) -> Option<(u64, Vec<u32>)> {
    if packet.get(1) != Some(&206) || packet[0] & 0x1f != 15 || packet.get(12..16)? != b"REMB" {
        return None;
    }
    let count = usize::from(*packet.get(16)?);
    let exponent = packet.get(17)? >> 2;
    let mantissa = u32::from_be_bytes(packet.get(16..20)?.try_into().ok()?) & 0x3_ffff;
    let ssrcs = (0..count)
        .filter_map(|index| {
            let at = 20 + index * 4;
            Some(u32::from_be_bytes(packet.get(at..at + 4)?.try_into().ok()?))
        })
        .collect();
    Some((u64::from(mantissa) << exponent, ssrcs))
}

pub fn bandwidth_estimate(mut rtcp: &[u8], ssrc: u32) -> Option<u64> {
    let mut lowest = None;
    while rtcp.len() >= 4 {
        let length = (usize::from(u16::from_be_bytes([rtcp[2], rtcp[3]])) + 1) * 4;
        if let Some((bitrate, ssrcs)) = remb(&rtcp[..length.min(rtcp.len())])
            && ssrcs.contains(&ssrc)
        {
            lowest = Some(lowest.map_or(bitrate, |lowest: u64| lowest.min(bitrate)));
        }
        rtcp = rtcp.get(length..).unwrap_or_default();
    }
    lowest
}

pub struct History {
    packets: Vec<Option<(u16, Vec<u8>)>>,
}

impl Default for History {
    fn default() -> Self {
        Self {
            packets: vec![None; 2048],
        }
    }
}

impl History {
    pub fn remember(&mut self, packet: &[u8]) {
        if let Some(sent) = parse(packet) {
            let slot = usize::from(sent.sequence) % self.packets.len();
            self.packets[slot] = Some((sent.sequence, packet.to_vec()));
        }
    }

    pub fn get(&self, sequence: u16) -> Option<&[u8]> {
        match &self.packets[usize::from(sequence) % self.packets.len()] {
            Some((kept, packet)) if *kept == sequence => Some(packet),
            _ => None,
        }
    }
}

pub fn nacked(mut rtcp: &[u8], media: u32) -> Vec<u16> {
    let mut lost = vec![];
    while rtcp.len() >= 4 {
        let length = (usize::from(u16::from_be_bytes([rtcp[2], rtcp[3]])) + 1) * 4;
        let packet = &rtcp[..length.min(rtcp.len())];
        if packet[1] == 205
            && packet[0] & 0x1f == 1
            && packet.get(8..12) == Some(&media.to_be_bytes()[..])
        {
            for entry in packet[12..].chunks_exact(4) {
                let first = u16::from_be_bytes([entry[0], entry[1]]);
                let mask = u16::from_be_bytes([entry[2], entry[3]]);
                lost.push(first);
                lost.extend(
                    (0..16)
                        .filter(|bit| mask & (1 << bit) != 0)
                        .map(|bit| first.wrapping_add(bit + 1)),
                );
            }
        }
        rtcp = rtcp.get(length..).unwrap_or_default();
    }
    lost
}

pub fn is_rtcp(packet: &[u8]) -> bool {
    packet.get(1).is_some_and(|kind| (192..=223).contains(kind))
}

pub fn nack(sender: u32, media: u32, lost: &[u16]) -> Vec<u8> {
    let mut entries: Vec<(u16, u16)> = vec![];
    for &sequence in lost {
        match entries.last_mut() {
            Some((first, mask)) if (1..=16).contains(&sequence.wrapping_sub(*first)) => {
                *mask |= 1 << (sequence.wrapping_sub(*first) - 1);
            }
            _ => entries.push((sequence, 0)),
        }
    }
    let words = 2 + entries.len() as u16;
    let mut packet = vec![0x81, 205];
    packet.extend_from_slice(&words.to_be_bytes());
    packet.extend_from_slice(&sender.to_be_bytes());
    packet.extend_from_slice(&media.to_be_bytes());
    for (first, mask) in entries {
        packet.extend_from_slice(&first.to_be_bytes());
        packet.extend_from_slice(&mask.to_be_bytes());
    }
    packet
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub payload_type: u8,
    pub marker: bool,
    pub sequence: u16,
    pub timestamp: u32,
    pub ssrc: u32,
    pub payload: Vec<u8>,
    pub orientation: Option<Orientation>,
}

impl Held {
    pub fn new(packet: &Packet<'_>) -> Self {
        Self {
            payload_type: packet.payload_type,
            marker: packet.marker,
            sequence: packet.sequence,
            timestamp: packet.timestamp,
            ssrc: packet.ssrc,
            payload: packet.payload.to_vec(),
            orientation: packet.orientation,
        }
    }

    pub fn packet(&self) -> Packet<'_> {
        Packet {
            payload_type: self.payload_type,
            marker: self.marker,
            sequence: self.sequence,
            timestamp: self.timestamp,
            ssrc: self.ssrc,
            payload: &self.payload,
            orientation: self.orientation,
        }
    }

    pub fn unwrap_rtx(packet: &Packet<'_>, media: u32) -> Option<Self> {
        let (sequence, payload) = packet.payload.split_first_chunk::<2>()?;
        if payload.is_empty() {
            return None;
        }
        let payload_type = [Codec::Vp8, Codec::H264, Codec::H265, Codec::Av1]
            .into_iter()
            .map(Codec::payload_types)
            .find(|&(_, rtx)| rtx == packet.payload_type)
            .map_or(packet.payload_type, |(media, _)| media);
        Some(Self {
            payload_type,
            marker: packet.marker,
            sequence: u16::from_be_bytes(*sequence),
            timestamp: packet.timestamp,
            ssrc: media,
            payload: payload.to_vec(),
            orientation: packet.orientation,
        })
    }
}

const GIVE_UP: std::time::Duration = std::time::Duration::from_millis(300);
const ASK_AGAIN: std::time::Duration = std::time::Duration::from_millis(80);
const ASKS: u32 = 3;
const HELD: usize = 1000;
const MAX_MISSING: usize = HELD;
const MAX_ASKED: usize = 256;

#[derive(Default)]
pub struct Reorder {
    next: Option<u64>,
    highest: Option<u64>,
    held: std::collections::BTreeMap<u64, Held>,
    missing: std::collections::BTreeMap<u64, Missing>,
    first: Option<u64>,
    received: u64,
}

struct Missing {
    since: std::time::Instant,
    asked: Option<std::time::Instant>,
    asks: u32,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Arrival {
    New,
    Recovered,
    Late,
}

impl Reorder {
    fn extend(&self, sequence: u16) -> u64 {
        match self.highest {
            None => (1 << 32) + u64::from(sequence),
            Some(highest) => {
                let step = sequence.wrapping_sub(highest as u16) as i16;
                highest.wrapping_add_signed(i64::from(step))
            }
        }
    }

    pub fn insert(&mut self, packet: Held, now: std::time::Instant) -> Arrival {
        let sequence = self.extend(packet.sequence);
        let next = *self.next.get_or_insert(sequence);
        self.first.get_or_insert(sequence);
        if sequence < next || self.held.contains_key(&sequence) {
            return Arrival::Late;
        }
        self.received += 1;
        let recovered = self.missing.remove(&sequence).is_some();
        match self.highest {
            Some(highest) if sequence > highest + HELD as u64 => {
                self.held.clear();
                self.missing.clear();
                self.next = Some(sequence);
            }
            Some(highest)
                if sequence > highest + 1
                    && self.missing.len() + (sequence - highest - 1) as usize <= MAX_MISSING =>
            {
                for gap in highest + 1..sequence {
                    self.missing.insert(
                        gap,
                        Missing {
                            since: now,
                            asked: None,
                            asks: 0,
                        },
                    );
                }
            }
            _ => {}
        }
        if self.highest.is_none_or(|highest| sequence > highest) {
            self.highest = Some(sequence);
        }
        self.held.insert(sequence, packet);
        if recovered {
            Arrival::Recovered
        } else {
            Arrival::New
        }
    }

    pub fn ready(&mut self, now: std::time::Instant) -> (Vec<Held>, u64) {
        let mut ready = vec![];
        let mut skipped = 0;
        while let Some(next) = self.next {
            if let Some(packet) = self.held.remove(&next) {
                ready.push(packet);
                self.next = Some(next + 1);
                continue;
            }
            let Some(&after) = self.held.keys().next() else {
                break;
            };
            let waited = self
                .missing
                .get(&next)
                .is_none_or(|missing| now.duration_since(missing.since) >= GIVE_UP);
            if !waited && self.held.len() < HELD {
                break;
            }
            skipped += after - next;
            self.missing.retain(|&sequence, _| sequence > after);
            self.next = Some(after);
        }
        (ready, skipped)
    }

    pub fn to_ask(&mut self, now: std::time::Instant) -> Vec<u16> {
        let mut asking = vec![];
        for (&sequence, missing) in &mut self.missing {
            let due = missing
                .asked
                .is_none_or(|asked| now.duration_since(asked) >= ASK_AGAIN);
            if asking.len() >= MAX_ASKED {
                break;
            }
            if missing.asks < ASKS && due {
                missing.asked = Some(now);
                missing.asks += 1;
                asking.push(sequence as u16);
            }
        }
        asking
    }

    pub fn counts(&self) -> Option<(u32, u32)> {
        let (first, highest) = (self.first?, self.highest?);
        let expected = highest + 1 - first;
        Some((
            highest as u32,
            expected.saturating_sub(self.received) as u32,
        ))
    }
}

pub fn receiver_report(
    sender: u32,
    media: u32,
    (highest, lost, fraction): (u32, u32, u8),
    (last_report, delay): (u32, u32),
) -> Vec<u8> {
    let mut packet = vec![0x81, 201, 0, 7];
    packet.extend_from_slice(&sender.to_be_bytes());
    packet.extend_from_slice(&media.to_be_bytes());
    packet.extend_from_slice(&((u32::from(fraction) << 24) | lost.min(0x7f_ffff)).to_be_bytes());
    for word in [highest, 0, last_report, delay] {
        packet.extend_from_slice(&word.to_be_bytes());
    }
    packet
}

pub fn report_blocks(rtcp: &[u8]) -> Vec<(u32, u32, u32)> {
    blocks(rtcp)
        .into_iter()
        .map(|block| (block.ssrc, block.lost, block.highest))
        .collect()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reception {
    pub ssrc: u32,
    pub fraction_lost: u8,
    pub lost: u32,
    pub highest: u32,
    pub jitter: u32,
    pub last_report: u32,
    pub delay: u32,
}

pub fn reception(rtcp: &[u8], ssrc: u32) -> Option<Reception> {
    blocks(rtcp).into_iter().rfind(|block| block.ssrc == ssrc)
}

fn blocks(mut rtcp: &[u8]) -> Vec<Reception> {
    let mut blocks = vec![];
    while rtcp.len() >= 4 {
        let length = (usize::from(u16::from_be_bytes([rtcp[2], rtcp[3]])) + 1) * 4;
        let packet = &rtcp[..length.min(rtcp.len())];
        let word = |at: usize| {
            packet
                .get(at..at + 4)
                .map(|bytes| u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
        };
        let first = match packet[1] {
            200 => Some(28),
            201 => Some(8),
            _ => None,
        };
        for at in first.into_iter().flat_map(|first| {
            (0..usize::from(packet[0] & 0x1f)).map(move |block| first + block * 24)
        }) {
            let block = || {
                let lost = word(at + 4)?;
                Some(Reception {
                    ssrc: word(at)?,
                    fraction_lost: (lost >> 24) as u8,
                    lost: lost & 0x00ff_ffff,
                    highest: word(at + 8)?,
                    jitter: word(at + 12)?,
                    last_report: word(at + 16)?,
                    delay: word(at + 20)?,
                })
            };
            blocks.extend(block());
        }
        rtcp = rtcp.get(length..).unwrap_or_default();
    }
    blocks
}

pub fn round_trip(
    sent: std::time::Instant,
    received: std::time::Instant,
    delay: u32,
) -> Option<std::time::Duration> {
    let held = std::time::Duration::from_micros(u64::from(delay) * 1_000_000 / 65_536);
    received.checked_duration_since(sent)?.checked_sub(held)
}

pub fn sender_reports(mut rtcp: &[u8]) -> Vec<(u32, u32)> {
    let mut reports = vec![];
    while rtcp.len() >= 4 {
        let length = (usize::from(u16::from_be_bytes([rtcp[2], rtcp[3]])) + 1) * 4;
        if rtcp[1] == 200
            && let Some(header) = rtcp.get(4..16)
        {
            let sender = u32::from_be_bytes([header[0], header[1], header[2], header[3]]);
            let middle = u32::from_be_bytes([header[6], header[7], header[8], header[9]]);
            reports.push((sender, middle));
        }
        rtcp = rtcp.get(length..).unwrap_or_default();
    }
    reports
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_report_blocks() {
        let report = receiver_report(1, 77, (1000, 12, 3), (0, 0));
        let both = [report.clone(), receiver_report(1, 78, (40, 0, 0), (0, 0))].concat();
        assert_eq!(report_blocks(&report), [(77, 12, 1000)]);
        assert_eq!(report_blocks(&both), [(77, 12, 1000), (78, 0, 40)]);
        assert!(report_blocks(&picture_loss(1, 77)).is_empty());
    }

    #[test]
    fn reads_what_a_report_says_about_one_ssrc() {
        let report = receiver_report(1, 77, (1000, 12, 30), (0x1234_5678, 6554));
        let both = [receiver_report(1, 78, (40, 0, 0), (0, 0)), report].concat();
        assert_eq!(
            reception(&both, 77),
            Some(Reception {
                ssrc: 77,
                fraction_lost: 30,
                lost: 12,
                highest: 1000,
                jitter: 0,
                last_report: 0x1234_5678,
                delay: 6554,
            })
        );
        assert_eq!(reception(&both, 79), None);
    }

    #[test]
    fn measures_the_round_trip_from_an_echoed_sender_report() {
        use std::time::{Duration, Instant};
        let sent = Instant::now();
        let received = sent + Duration::from_millis(350);
        let trip = round_trip(sent, received, 6554).unwrap();
        assert!(
            trip.abs_diff(Duration::from_millis(250)) < Duration::from_millis(1),
            "{trip:?}"
        );
        assert_eq!(
            round_trip(sent, received, 0),
            Some(Duration::from_millis(350))
        );
        assert_eq!(
            round_trip(sent, received, 65_536),
            None,
            "held longer than the trip"
        );
        assert_eq!(round_trip(received, sent, 0), None, "from the future");
    }

    #[test]
    fn packetizes_frames_with_vp8_descriptors() {
        let mut packetizer = Packetizer::new(77, Codec::Vp8);
        let frame: Vec<u8> = (0..2500u32).map(|index| index as u8).collect();
        let packets = packetizer.packets(&frame, 9000, false);
        assert_eq!(packets.len(), 3);
        let mut joined = vec![];
        for (index, packet) in packets.iter().enumerate() {
            assert_eq!(packet[0], 0x90, "version 2, with extensions");
            assert_eq!(packet[1] & 0x7f, VP8);
            assert_eq!(packet[1] & 0x80 != 0, index == 2, "marker on the last");
            assert_eq!(&packet[4..8], &9000u32.to_be_bytes());
            assert_eq!(&packet[8..12], &77u32.to_be_bytes());
            assert_eq!(rtp_clear_len(packet), Some(16));
            let transport = (index + 1) as u8;
            assert_eq!(
                &packet[12..28],
                &[
                    0xbe, 0xde, 0, 3, 0x51, 0, transport, 0x70, 1, 0xb2, b'1', b'0', b'0', 0, 0, 0
                ]
            );
            let descriptor = &packet[28..32];
            assert_eq!(descriptor[0], if index == 0 { 0x90 } else { 0x80 });
            joined.extend_from_slice(&packet[32..]);
        }
        assert_eq!(joined, frame);
        let sequence = |packet: &Vec<u8>| u16::from_be_bytes([packet[2], packet[3]]);
        assert_eq!(sequence(&packets[1]), sequence(&packets[0]).wrapping_add(1));
        let picture = |packet: &Vec<u8>| u16::from_be_bytes([packet[30], packet[31]]) & 0x7fff;
        let next = packetizer.packets(&[1], 12000, false);
        assert_eq!(picture(&next[0]), (picture(&packets[0]) + 1) & 0x7fff);
    }

    #[test]
    fn seals_and_opens_both_modes() {
        for mode in Transport::MODES {
            let mut transport = Transport::new(mode, &[7; 32]).unwrap();
            let mut packet = Packetizer::new(1, Codec::Vp8)
                .packets(b"frame", 0, false)
                .remove(0);
            let plain = packet.clone();
            let clear = rtp_clear_len(&packet).unwrap();
            transport.seal(&mut packet, clear).unwrap();
            assert_eq!(packet.len(), plain.len() + 20);
            assert_eq!(packet[..clear], plain[..clear], "the header stays readable");
            assert_ne!(packet[clear..plain.len()], plain[clear..]);
            assert_eq!(transport.open(&packet, clear), Some(plain));
            packet[clear] ^= 1;
            assert_eq!(transport.open(&packet, clear), None, "tampering fails");
        }
        assert!(Transport::new("xsalsa20_poly1305", &[0; 32]).is_err());
    }

    fn packet(sequence: u16, timestamp: u32, marker: bool, payload: &[u8]) -> Vec<u8> {
        let mut packet = vec![0x80, if marker { 0x80 } else { 0 } | H264];
        packet.extend_from_slice(&sequence.to_be_bytes());
        packet.extend_from_slice(&timestamp.to_be_bytes());
        packet.extend_from_slice(&9u32.to_be_bytes());
        packet.extend_from_slice(payload);
        packet
    }

    #[test]
    fn reassembles_what_the_packetizer_cut() {
        let mut packetizer = Packetizer::new(5, Codec::Vp8);
        let mut assembler = Assembler::new(Codec::Vp8);
        let keyframe: Vec<u8> = [0x10]
            .into_iter()
            .chain((0..3000).map(|index| index as u8))
            .collect();
        let delta = vec![0x11; 1500];
        let mut frames = vec![];
        for (index, frame) in [&keyframe, &delta].into_iter().enumerate() {
            for sent in packetizer.packets(frame, index as u32 * 3000, false) {
                let packet = parse(&sent).unwrap();
                assert_eq!((packet.ssrc, packet.payload_type), (5, VP8));
                frames.extend(assembler.push(&packet).frame);
            }
        }
        assert_eq!(frames.len(), 2);
        assert_eq!((frames[0].keyframe, &frames[0].data), (true, &keyframe));
        assert_eq!((frames[1].keyframe, &frames[1].data), (false, &delta));
    }

    #[test]
    fn drops_frames_after_a_loss_until_a_keyframe() {
        let mut packetizer = Packetizer::new(5, Codec::Vp8);
        let mut assembler = Assembler::new(Codec::Vp8);
        let delta = vec![0x11; 2500];
        let mut pushed: Vec<Pushed> = packetizer
            .packets(&delta, 0, false)
            .iter()
            .map(|sent| assembler.push(&parse(sent).unwrap()))
            .collect();
        assert!(pushed.iter().all(|pushed| pushed.frame.is_none()));
        let keyframe = vec![0x10; 2500];
        let mut sent = packetizer.packets(&keyframe, 3000, false);
        sent.remove(1);
        pushed = sent
            .iter()
            .map(|sent| assembler.push(&parse(sent).unwrap()))
            .collect();
        assert!(
            pushed.last().unwrap().lost,
            "a missing packet asks for a keyframe"
        );
        let whole = packetizer.packets(&keyframe, 6000, false);
        let last = whole
            .iter()
            .map(|sent| assembler.push(&parse(sent).unwrap()))
            .last()
            .unwrap();
        assert_eq!(last.frame.map(|frame| frame.keyframe), Some(true));
    }

    #[test]
    fn asks_for_a_keyframe_until_one_comes() {
        let mut packetizer = Packetizer::new(5, Codec::Vp8);
        let mut assembler = Assembler::new(Codec::Vp8);
        let delta = vec![0x11; 500];
        let pushed = packetizer
            .packets(&delta, 0, false)
            .iter()
            .map(|sent| assembler.push(&parse(sent).unwrap()))
            .last()
            .unwrap();
        assert!(pushed.lost, "nothing to decode yet");
        let padding = Packet {
            payload_type: VP8,
            marker: false,
            sequence: packetizer.sequence,
            timestamp: 0,
            ssrc: 5,
            payload: &[],
            orientation: None,
        };
        packetizer.sequence = packetizer.sequence.wrapping_add(1);
        assert_eq!(assembler.push(&padding), Pushed::default());
        let keyframe = vec![0x10; 500];
        let pushed = packetizer
            .packets(&keyframe, 3000, false)
            .iter()
            .map(|sent| assembler.push(&parse(sent).unwrap()))
            .last()
            .unwrap();
        assert_eq!(pushed.frame.map(|frame| frame.data), Some(keyframe));
        assembler.wait_for_keyframe();
        let pushed = packetizer
            .packets(&delta, 6000, false)
            .iter()
            .map(|sent| assembler.push(&parse(sent).unwrap()))
            .last()
            .unwrap();
        assert!(
            pushed.frame.is_none() && pushed.lost,
            "the decoder missed a frame"
        );
    }

    #[test]
    fn puts_packets_back_in_order_and_asks_for_lost_ones() {
        let start = std::time::Instant::now();
        let at = |ms: u64| start + std::time::Duration::from_millis(ms);
        let held = |sequence: u16| Held {
            payload_type: VP8,
            marker: false,
            sequence,
            timestamp: 0,
            ssrc: 5,
            payload: vec![sequence as u8],
            orientation: None,
        };
        let sequences =
            |ready: Vec<Held>| -> Vec<u16> { ready.iter().map(|held| held.sequence).collect() };
        let mut reorder = Reorder::default();
        for sequence in [65534, 65535, 1] {
            assert_eq!(reorder.insert(held(sequence), at(0)), Arrival::New);
        }
        assert_eq!(sequences(reorder.ready(at(0)).0), [65534, 65535]);
        assert_eq!(reorder.to_ask(at(0)), [0], "asked for at once");
        assert!(reorder.to_ask(at(10)).is_empty(), "not again so soon");
        assert_eq!(reorder.insert(held(0), at(20)), Arrival::Recovered);
        assert_eq!(sequences(reorder.ready(at(20)).0), [0, 1]);
        assert_eq!(reorder.insert(held(0), at(30)), Arrival::Late);

        reorder.insert(held(4), at(100));
        assert_eq!(reorder.to_ask(at(100)), [2, 3]);
        assert_eq!(reorder.to_ask(at(180)), [2, 3]);
        assert_eq!(reorder.to_ask(at(260)), [2, 3]);
        assert!(reorder.to_ask(at(340)).is_empty());
        assert_eq!(reorder.ready(at(399)), (vec![], 0));
        let (ready, skipped) = reorder.ready(at(400));
        assert_eq!((sequences(ready), skipped), (vec![4], 2));
        assert_eq!(reorder.insert(held(3), at(410)), Arrival::Late);
        assert_eq!(reorder.counts(), Some((65536 + 4, 2)), "one wrap, two lost");
    }

    #[test]
    fn bounds_what_a_sender_skipping_ahead_runs_up() {
        let at = |ms: u64| std::time::Instant::now() + std::time::Duration::from_millis(ms);
        let held = |sequence: u16| Held {
            payload_type: VP8,
            marker: false,
            sequence,
            timestamp: 0,
            ssrc: 5,
            payload: vec![0],
            orientation: None,
        };
        let mut reorder = Reorder::default();
        let mut sequence = 0u16;
        for _ in 0..2000 {
            reorder.insert(held(sequence), at(0));
            sequence = sequence.wrapping_add(HELD as u16 - 1);
        }
        assert!(reorder.missing.len() <= MAX_MISSING);
        assert!(reorder.to_ask(at(0)).len() <= MAX_ASKED);
    }

    #[test]
    fn drops_a_frame_that_never_ends() {
        let mut packetizer = Packetizer::new(5, Codec::Vp8);
        let mut assembler = Assembler::new(Codec::Vp8);
        let huge = vec![0x10; MAX_FRAME + 4096];
        let last = packetizer
            .packets(&huge, 0, false)
            .iter()
            .map(|sent| assembler.push(&parse(sent).unwrap()))
            .last()
            .unwrap();
        assert_eq!(last.frame, None);
        assert!(assembler.frame.len() <= MAX_FRAME);
        let keyframe = vec![0x10; 2500];
        let last = packetizer
            .packets(&keyframe, 3000, false)
            .iter()
            .map(|sent| assembler.push(&parse(sent).unwrap()))
            .last()
            .unwrap();
        assert_eq!(last.frame.map(|frame| frame.data), Some(keyframe));
    }

    #[test]
    fn drops_an_av1_element_that_never_ends() {
        let mut assembler = Assembler::new(Codec::Av1);
        let mut payload = vec![0x50, 0x32];
        payload.resize(CHUNK, 7);
        for sequence in 0..(2 * MAX_FRAME / CHUNK) as u16 {
            assembler.push(&Packet {
                payload_type: AV1,
                marker: false,
                sequence,
                timestamp: 3000,
                ssrc: 5,
                payload: &payload,
                orientation: None,
            });
            payload[..2].copy_from_slice(&[0xd0, 7]);
        }
        assert!(assembler.obu.len() <= MAX_FRAME);
    }

    fn extended(profile: u16, elements: &[u8]) -> Vec<u8> {
        let mut packet = vec![0x90, VP8, 0, 1, 0, 0, 0, 9, 0, 0, 0, 5];
        let words = elements.len().div_ceil(4);
        packet.extend_from_slice(&profile.to_be_bytes());
        packet.extend_from_slice(&(words as u16).to_be_bytes());
        packet.extend_from_slice(elements);
        packet.resize(HEADER + 4 + words * 4, 0);
        packet.push(0x42);
        packet
    }

    #[test]
    fn reads_the_video_orientation_at_discords_id() {
        for (byte, turns) in [(0, 0), (1, 1), (2, 2), (3, 3)] {
            let packet = extended(0xbede, &[0x51, 0, 7, 0x40, byte, 0xb2, b'1', b'0', b'0']);
            let parsed = parse(&packet).unwrap();
            assert_eq!(parsed.payload, &[0x42]);
            assert_eq!(
                parsed.orientation,
                Some(Orientation { turns, flip: false }),
                "{} degrees",
                u32::from(turns) * 90
            );
        }
        let turned =
            |profile, elements: &[u8]| parse(&extended(profile, elements)).unwrap().orientation;
        assert_eq!(
            turned(0xbede, &[0x40, 0x0d]),
            Some(Orientation {
                turns: 1,
                flip: true
            })
        );
        assert_eq!(turned(0xbede, &[0, 0, 0x40, 2]).map(|o| o.turns), Some(2));
        assert_eq!(
            turned(0x1000, &[5, 2, 0, 9, 0, 4, 1, 3]).map(|o| o.turns),
            Some(3)
        );
        assert_eq!(turned(0xbede, &[0x51, 0, 7, 0x70, 1]), None);
        assert_eq!(turned(0xbede, &[]), None);
        assert_eq!(turned(0xbede, &[0x5f, 0]), None);
        let mut packetizer = Packetizer::new(5, Codec::H264);
        let own = packetizer.packets(&[0, 0, 0, 1, 0x65, 1, 2], 0, true);
        assert_eq!(parse(&own[0]).unwrap().orientation, None);
        let sent = extended(0xbede, &[0x40, 1, 0, 0, 0, 0]);
        let resent = parse(&sent).unwrap();
        let resent = Packet {
            payload: &[0, 7, 1],
            ..resent
        };
        assert_eq!(
            Held::unwrap_rtx(&resent, 4)
                .unwrap()
                .orientation
                .map(|o| o.turns),
            Some(1)
        );
    }

    #[test]
    fn unwraps_resent_packets() {
        let mut packetizer = Packetizer::new(5, Codec::H264);
        let frame = [&[0, 0, 0, 1, 0x41][..], &[7; 20]].concat();
        let original = packetizer.packets(&frame, 3000, false).remove(0);
        let again = packetizer.retransmit(&original, 6).unwrap();
        let resent = parse(&again).unwrap();
        assert_eq!(resent.ssrc, 6);
        let unwrapped = Held::unwrap_rtx(&resent, 5).unwrap();
        let original = parse(&original).unwrap();
        assert_eq!(unwrapped, Held::new(&original));
        let padding = Packet {
            payload: &[],
            ..resent
        };
        assert_eq!(Held::unwrap_rtx(&padding, 5), None);
    }

    #[test]
    fn writes_nacks_and_receiver_reports_that_read_back() {
        let lost = [65530, 65531, 65535, 4, 40];
        let packet = nack(1, 2, &lost);
        assert_eq!(
            packet.len(),
            12 + 2 * 4,
            "65531 to 4 ride on 65530's bitmask"
        );
        assert_eq!(nacked(&packet, 2), lost);
        assert!(nacked(&packet, 3).is_empty());
        let report = receiver_report(1, 2, (70000, 3, 25), (0x1234_5678, 655));
        assert_eq!(report.len(), 32);
        let described = &rtcp_kinds(&report)[0];
        assert_eq!(described.0, "201/1");
        assert_eq!(
            described.1,
            "from 1: ssrc 2 lost 25/256 total 3 highest 70000 jitter 0 lsr 305419896 dlsr 655"
        );
        let sent = sender_report(9, std::time::SystemTime::UNIX_EPOCH, 0, 0, 0);
        assert_eq!(sender_reports(&sent), [(9, (2_208_988_800u32 << 16))]);
    }

    #[test]
    fn packetizes_and_reassembles_h265() {
        let mut packetizer = Packetizer::new(5, Codec::H265);
        let mut assembler = Assembler::new(Codec::H265);
        let idr: Vec<u8> = [19 << 1, 0x01]
            .into_iter()
            .chain((0..3000u32).map(|index| (index % 251) as u8 + 1))
            .collect();
        let keyframe = [
            &[0, 0, 0, 1, 32 << 1, 0x01, 0x0c][..],
            &[0, 0, 0, 1, 33 << 1, 0x01, 0x01],
            &[0, 0, 0, 1, 34 << 1, 0x01, 0xc1],
            &[0, 0, 0, 1],
            &idr,
        ]
        .concat();
        let delta = [&[0, 0, 0, 1, 1 << 1, 0x01][..], &[7; 200]].concat();
        let mut frames = vec![];
        for (index, frame) in [&keyframe, &delta].into_iter().enumerate() {
            let sent = packetizer.packets(frame, index as u32 * 3000, false);
            if index == 0 {
                assert_eq!(sent.len(), 6);
                assert_eq!(
                    &sent[3][28..31],
                    &[49 << 1, 0x01, 0x80 | 19],
                    "starting the IDR slice"
                );
                assert_eq!(sent[5][30], 0x40 | 19, "ending it");
            }
            for packet in &sent {
                let packet = parse(packet).unwrap();
                assert_eq!(packet.payload_type, H265);
                frames.extend(assembler.push(&packet).frame);
            }
        }
        assert_eq!(frames.len(), 2);
        assert_eq!((frames[0].keyframe, &frames[0].data), (true, &keyframe));
        assert_eq!((frames[1].keyframe, &frames[1].data), (false, &delta));
    }

    fn obu(kind: u8, payload: &[u8]) -> Vec<u8> {
        let mut obu = vec![kind << 3 | OBU_HAS_SIZE];
        write_leb128(payload.len(), &mut obu);
        obu.extend_from_slice(payload);
        obu
    }

    fn av1_recording() -> Vec<Vec<u8>> {
        let file = include_bytes!("../../../testing/fixtures/stream-av1.obu");
        let mut units: Vec<Vec<u8>> = vec![];
        let mut rest = &file[..];
        while let Some(&header) = rest.first() {
            let (size, used) = read_leb128(&rest[1..]).unwrap();
            let length = 1 + used + size;
            if (header >> 3) & 0x0f == OBU_TEMPORAL_DELIMITER {
                units.push(vec![]);
            }
            units.last_mut().unwrap().extend_from_slice(&rest[..length]);
            rest = &rest[length..];
        }
        units
    }

    #[test]
    fn packetizes_and_reassembles_av1() {
        let mut packetizer = Packetizer::new(5, Codec::Av1);
        let mut assembler = Assembler::new(Codec::Av1);
        let units = av1_recording();
        assert_eq!(units.len(), 30);
        let mut frames = vec![];
        let mut keyframes = vec![];
        for (index, unit) in units.iter().enumerate() {
            let keyframe = obu_elements(unit)
                .unwrap()
                .iter()
                .any(|element| (element[0] >> 3) & 0x0f == OBU_SEQUENCE_HEADER);
            keyframes.push(keyframe);
            let sent = packetizer.packets(unit, index as u32 * 3000, keyframe);
            for (at, packet) in sent.iter().enumerate() {
                let packet = parse(packet).unwrap();
                assert_eq!(packet.payload_type, AV1);
                assert!(packet.payload.len() <= CHUNK);
                assert_eq!(packet.marker, at + 1 == sent.len());
                assert_eq!(packet.payload[0] & 0x08 != 0, keyframe && at == 0);
                frames.extend(assembler.push(&packet).frame);
            }
        }
        assert_eq!(keyframes.iter().filter(|&&key| key).count(), 2);
        assert_eq!(frames.len(), 30);
        for ((frame, unit), keyframe) in frames.iter().zip(&units).zip(keyframes) {
            assert_eq!(frame.keyframe, keyframe);
            assert_eq!(obu_elements(&frame.data), obu_elements(unit));
            assert_ne!((frame.data[0] >> 3) & 0x0f, OBU_TEMPORAL_DELIMITER);
        }
    }

    #[test]
    fn packetizes_av1_as_dave_leaves_it() {
        let mut packetizer = Packetizer::new(5, Codec::Av1);
        let mut assembler = Assembler::new(Codec::Av1);
        let tile: Vec<u8> = (0..2500u32).map(|index| (index % 251) as u8).collect();
        let last = [&[6 << 3][..], &[9; 40], b"trailer\xfa\xfa"].concat();
        let frame = [
            obu(OBU_TEMPORAL_DELIMITER, &[]),
            obu(OBU_SEQUENCE_HEADER, &[1; 11]),
            obu(6, &tile),
            obu(OBU_PADDING, &[0; 8]),
            last.clone(),
        ]
        .concat();
        let sent = packetizer.packets(&frame, 0, true);
        assert_eq!(sent.len(), 3);
        let payloads: Vec<&[u8]> = sent
            .iter()
            .map(|packet| parse(packet).unwrap().payload)
            .collect();
        let headers: Vec<u8> = payloads.iter().map(|payload| payload[0]).collect();
        assert_eq!(
            headers,
            [0x40 | 2 << 4 | 0x08, 0xc0 | 1 << 4, 0x80 | 2 << 4]
        );
        assert_eq!(&payloads[0][1..3], &[12, OBU_SEQUENCE_HEADER << 3]);
        let mut frames = vec![];
        for packet in &sent {
            frames.extend(assembler.push(&parse(packet).unwrap()).frame);
        }
        let expected = [obu(OBU_SEQUENCE_HEADER, &[1; 11]), obu(6, &tile), last].concat();
        assert_eq!(frames.len(), 1);
        assert_eq!((frames[0].keyframe, &frames[0].data), (true, &expected));

        let small: Vec<u8> = (0..5).flat_map(|index| obu(6, &[index; 20])).collect();
        let sent = packetizer.packets(&small, 3000, false);
        assert_eq!(sent.len(), 1);
        assert_eq!(
            parse(&sent[0]).unwrap().payload[0],
            0,
            "five elements, each sized"
        );
        let frame = assembler.push(&parse(&sent[0]).unwrap()).frame.unwrap();
        assert!(!frame.keyframe);
        assert_eq!(obu_elements(&frame.data), obu_elements(&small));
        assert_eq!(
            frame.data.len(),
            small.len() - 1,
            "the last without its size"
        );

        let sent = packetizer.packets(&obu(6, &tile), 6000, false);
        assert!(assembler.push(&parse(&sent[0]).unwrap()).frame.is_none());
        let pushed = assembler.push(&parse(&sent[2]).unwrap());
        assert_eq!((pushed.frame, pushed.lost), (None, true));
        let sent = packetizer.packets(&small, 9000, false);
        assert!(assembler.push(&parse(&sent[0]).unwrap()).frame.is_none());
    }

    #[test]
    fn sends_nothing_of_a_malformed_av1_frame() {
        let malformed: [&[u8]; 6] = [
            &[0x80, 0x00],
            &[0x0a],
            &[0x0a, 0x80],
            &[0x0a, 0x02, 0xaa],
            &[0x0c],
            &[0x0c, 0x01],
        ];
        let mut packetizer = Packetizer::new(77, Codec::Av1);
        for frame in malformed {
            assert!(
                packetizer.packets(frame, 9000, true).is_empty(),
                "{frame:?}"
            );
        }
        assert!(
            packetizer
                .packets(&vec![0; MAX_FRAME + 1], 9000, false)
                .is_empty()
        );
    }

    #[test]
    fn keeps_av1_layers_apart() {
        let mut packetizer = Packetizer::new(77, Codec::Av1);
        let layered = |id: u8| vec![6 << 3 | OBU_EXTENSION | OBU_HAS_SIZE, id << 5, 3, 1, 2, 3];
        let frame = [
            obu(OBU_SEQUENCE_HEADER, &[1; 4]),
            layered(0),
            layered(0),
            layered(1),
        ]
        .concat();
        let sent = packetizer.packets(&frame, 0, true);
        let counts: Vec<u8> = sent
            .iter()
            .map(|packet| (parse(packet).unwrap().payload[0] >> 4) & 0x03)
            .collect();
        assert_eq!(counts, [3, 1]);
    }

    #[test]
    fn retransmits_av1_with_its_rtx_payload_type() {
        let mut packetizer = Packetizer::new(5, Codec::Av1);
        let original = packetizer
            .packets(&obu(OBU_SEQUENCE_HEADER, &[0xaa]), 3000, true)
            .remove(0);
        let resent = packetizer.retransmit(&original, 6).unwrap();
        let resent = parse(&resent).unwrap();
        assert_eq!(resent.payload_type, AV1_RTX);
        let restored = Held::unwrap_rtx(&resent, 5).unwrap();
        assert_eq!((restored.payload_type, restored.timestamp), (AV1, 3000));
        assert_eq!(restored.payload, parse(&original).unwrap().payload);
    }

    #[test]
    fn reads_and_writes_leb128() {
        for value in [0, 1, 127, 128, 1100, 16383, 16384, 1 << 30] {
            let mut bytes = vec![];
            write_leb128(value, &mut bytes);
            assert_eq!(bytes.len(), leb128_size(value));
            assert_eq!(read_leb128(&bytes), Some((value, bytes.len())));
        }
        assert_eq!(read_leb128(&[0x85, 0x80, 0x00]), Some((5, 3)));
        assert_eq!(read_leb128(&[0x80]), None);
    }

    #[test]
    fn packetizes_and_reassembles_h264() {
        let mut packetizer = Packetizer::new(5, Codec::H264);
        let mut assembler = Assembler::new(Codec::H264);
        let idr: Vec<u8> = [0x65]
            .into_iter()
            .chain((0..3000u32).map(|index| (index % 251) as u8 + 1))
            .collect();
        let keyframe = [
            &[0, 0, 0, 1, 0x67, 0x42, 0xc0, 0x1f][..],
            &[0, 0, 0, 1, 0x68, 0xce, 0x3c, 0x80],
            &[0, 0, 0, 1],
            &idr,
        ]
        .concat();
        let delta = [&[0, 0, 0, 1, 0x41][..], &[7; 200]].concat();
        let mut frames = vec![];
        for (index, frame) in [&keyframe, &delta].into_iter().enumerate() {
            let sent = packetizer.packets(frame, index as u32 * 3000, false);
            if index == 0 {
                assert_eq!(sent.len(), 5);
                assert_eq!(sent[2][28], (0x65 & 0xe0) | 28, "an FU-A indicator");
                assert_eq!(sent[2][29], 0x80 | 5, "starting an IDR slice");
                assert_eq!(sent[4][29], 0x40 | 5, "ending it");
            }
            for packet in &sent {
                let packet = parse(packet).unwrap();
                assert_eq!(packet.payload_type, H264);
                frames.extend(assembler.push(&packet).frame);
            }
        }
        assert_eq!(frames.len(), 2);
        assert_eq!((frames[0].keyframe, &frames[0].data), (true, &keyframe));
        assert_eq!((frames[1].keyframe, &frames[1].data), (false, &delta));
    }

    #[test]
    fn finds_nal_units_as_libwebrtc_does() {
        let frame = [
            0, 0, 0, 1, 0x41, 9, 0, 0, 0, 0, 1, 0x41, 8, 0, 0, 1, 0x68, 7,
        ];
        assert_eq!(
            nal_units(&frame),
            [&[0x41, 9, 0][..], &[0x41, 8], &[0x68, 7]]
        );
        assert!(nal_units(&[1, 2, 3]).is_empty());
    }

    #[test]
    fn reassembles_h264_units() {
        let mut assembler = Assembler::new(Codec::H264);
        let stap = [24, 0, 2, 0x67, 1, 0, 2, 0x68, 2];
        let first = [0x7c, 0x85, 10, 11];
        let last = [0x7c, 0x45, 12];
        assert_eq!(
            assembler.push(&parse(&packet(1, 90, false, &stap)).unwrap()),
            Pushed::default()
        );
        assembler.push(&parse(&packet(2, 90, false, &first)).unwrap());
        let frame = assembler
            .push(&parse(&packet(3, 90, true, &last)).unwrap())
            .frame
            .unwrap();
        assert!(frame.keyframe);
        assert_eq!(
            frame.data,
            [
                0, 0, 0, 1, 0x67, 1, 0, 0, 0, 1, 0x68, 2, 0, 0, 0, 1, 0x65, 10, 11, 12
            ]
        );
        let delta = assembler
            .push(&parse(&packet(4, 180, true, &[0x41, 7])).unwrap())
            .frame
            .unwrap();
        assert_eq!(
            (delta.keyframe, delta.data),
            (false, vec![0, 0, 0, 1, 0x41, 7])
        );
        assert_eq!(
            picture_loss(1, 2),
            [0x81, 206, 0, 2, 0, 0, 0, 1, 0, 0, 0, 2]
        );
    }

    #[test]
    fn sender_reports_say_when_a_timestamp_was() {
        let at = std::time::UNIX_EPOCH + std::time::Duration::from_millis(1_500);
        let report = sender_report(7, at, 90_000, 12, 3400);
        assert_eq!(report.len(), 28, "a header and 20 bytes of sender info");
        assert_eq!(&report[..4], &[0x80, 200, 0, 6]);
        assert!(is_rtcp(&report));
        let word = |at: usize| u32::from_be_bytes(report[at..at + 4].try_into().unwrap());
        assert_eq!(word(4), 7);
        assert_eq!(word(8), 2_208_988_801);
        assert_eq!(word(12), 1 << 31, "half a second");
        assert_eq!((word(16), word(20), word(24)), (90_000, 12, 3400));
    }

    #[test]
    fn describes_receiver_reports_and_remb() {
        let mut report = vec![0x81, 201, 0, 7, 0, 0, 0, 1];
        for word in [55u32, (12 << 24) | 3, 70_000, 9, 0, 0] {
            report.extend_from_slice(&word.to_be_bytes());
        }
        let mut remb = vec![0x8f, 206, 0, 5, 0, 0, 0, 1, 0, 0, 0, 0];
        remb.extend_from_slice(b"REMB");
        remb.extend_from_slice(&[1, 2 << 2 | 3, 0xd0, 0x90]);
        remb.extend_from_slice(&55u32.to_be_bytes());
        let kinds = rtcp_kinds(&[report.clone(), remb.clone()].concat());
        assert_eq!(
            kinds,
            [
                (
                    "201/1".to_owned(),
                    "from 1: ssrc 55 lost 12/256 total 3 highest 70000 jitter 9 lsr 0 dlsr 0"
                        .to_owned()
                ),
                ("206/15".to_owned(), "1000000 bit/s for [55]".to_owned()),
            ]
        );
        let compound = [report, remb].concat();
        assert_eq!(bandwidth_estimate(&compound, 55), Some(1_000_000));
        assert_eq!(
            bandwidth_estimate(&compound, 56),
            None,
            "about another stream"
        );
    }

    #[test]
    fn retransmits_what_viewers_report_lost() {
        let mut packetizer = Packetizer::new(77, Codec::H264);
        let mut history = History::default();
        let frame = [&[0, 0, 0, 1, 0x65][..], &[9; 3000]].concat();
        let sent = packetizer.packets(&frame, 9000, false);
        for packet in &sent {
            history.remember(packet);
        }
        let first = parse(&sent[0]).unwrap().sequence;
        let mut nack = vec![0x81, 205, 0, 3, 0, 0, 0, 1];
        nack.extend_from_slice(&77u32.to_be_bytes());
        nack.extend_from_slice(&first.to_be_bytes());
        nack.extend_from_slice(&0b10u16.to_be_bytes());
        let lost = nacked(&nack, 77);
        assert_eq!(lost, [first, first.wrapping_add(2)]);
        assert!(nacked(&nack, 78).is_empty(), "about another stream");
        let again = packetizer
            .retransmit(history.get(lost[1]).unwrap(), 79)
            .unwrap();
        let original = parse(&sent[2]).unwrap();
        let resent = parse(&again).unwrap();
        assert_eq!(
            (
                resent.payload_type,
                resent.ssrc,
                resent.timestamp,
                resent.marker
            ),
            (H264_RTX, 79, 9000, original.marker)
        );
        assert_eq!(&resent.payload[..2], &lost[1].to_be_bytes());
        assert_eq!(&resent.payload[2..], original.payload);
        assert_eq!(again[21], 0xc2, "the repaired stream id, not the stream id");
        assert!(history.get(first.wrapping_sub(1)).is_none(), "never sent");
        assert!(packetizer.retransmit(&again, 79).is_none(), "not video");
    }

    #[test]
    fn finds_keyframe_requests() {
        let report = [0x80, 201, 0, 1, 0, 0, 0, 1];
        let pli = [0x81, 206, 0, 2, 0, 0, 0, 1, 0, 0, 0, 2];
        assert!(!wants_keyframe(&report));
        assert!(wants_keyframe(&[&report[..], &pli[..]].concat()));
        assert!(is_rtcp(&pli) && !is_rtcp(&[0x90, VP8]));
    }
}
