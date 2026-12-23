//! USB smart card readers (CCID, the USB class 0x0B) without the system's
//! smart card service: a security key plugged into an Android phone, whose
//! bulk endpoints Java opens (`android/cards.rs`). This frames APDUs as
//! CCID messages (CCID 1.1 §6) and reads the answers back.
//!
//! Only readers that exchange whole APDUs are used (`dwFeatures` says short
//! or extended APDU level), which every security key is: YubiKey, Nitrokey,
//! Gnuk, SoloKeys, Token2. Readers working at the TPDU or character level
//! need T=0/T=1 done here and are refused.
#![cfg_attr(not(target_os = "android"), allow(dead_code))]
use std::time::Duration;
use web_time::Instant;

/// The CCID class descriptor's type, and its length.
const CCID_DESCRIPTOR: u8 = 0x21;
const CCID_DESCRIPTOR_LEN: usize = 0x36;
const INTERFACE_DESCRIPTOR: u8 = 0x04;
const SMART_CARD_CLASS: u8 = 0x0B;

/// `dwFeatures`' exchange levels.
const SHORT_APDU: u32 = 0x0002_0000;
const EXTENDED_APDU: u32 = 0x0004_0000;

/// Message types (CCID 1.1 §6.1, §6.2).
const POWER_ON: u8 = 0x62;
const POWER_OFF: u8 = 0x63;
const XFR_BLOCK: u8 = 0x6F;
const DATA_BLOCK: u8 = 0x80;
const SLOT_STATUS: u8 = 0x81;

const HEADER: usize = 10;
/// The longest message read: an extended APDU's answer and the header. A
/// reader claiming more is held to this.
pub const MAX_MESSAGE: usize = 65_544;
/// The most blocks one chained answer is gathered from.
const MAX_CHAINED: usize = 64;
/// How long one exchange may take, the reader's time extensions included:
/// a key waiting for a touch asks for more until it's touched.
pub const ANSWER: Duration = Duration::from_secs(30);

/// A reader's bulk endpoints, as the platform opens them.
pub trait Bulk {
    /// Writes one whole message.
    fn write(&self, data: &[u8]) -> Result<(), String>;
    /// Reads what the reader sends next (one USB transfer), or `None` if
    /// nothing came within `timeout`.
    fn read(&self, timeout: Duration) -> Result<Option<Vec<u8>>, String>;
}

/// What the reader's class descriptor says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Descriptor {
    /// It takes extended APDUs whole.
    pub extended: bool,
    /// The longest message it takes or sends.
    pub max_message: usize,
}

/// The CCID class descriptor of smart card interface `interface` among a
/// device's raw descriptors (Android's `getRawDescriptors`): `None` when
/// there isn't one, or the reader doesn't exchange whole APDUs.
pub fn descriptor(raw: &[u8], interface: u8) -> Option<Descriptor> {
    let mut at = 0;
    let mut inside = false;
    while at + 2 <= raw.len() {
        let len = usize::from(raw[at]);
        if len < 2 || at + len > raw.len() {
            return None;
        }
        let d = &raw[at..at + len];
        match d[1] {
            INTERFACE_DESCRIPTOR if len >= 9 => {
                // Alternate settings repeat the interface: the first counts.
                if inside && d[2] != interface {
                    return None;
                }
                inside = d[2] == interface && d[5] == SMART_CARD_CLASS;
            }
            // Some keys put it after their endpoints: it's still theirs.
            CCID_DESCRIPTOR if inside && len >= CCID_DESCRIPTOR_LEN => {
                let features = u32::from_le_bytes([d[40], d[41], d[42], d[43]]);
                let max = u32::from_le_bytes([d[44], d[45], d[46], d[47]]) as usize;
                if features & (SHORT_APDU | EXTENDED_APDU) == 0 {
                    return None;
                }
                return Some(Descriptor {
                    extended: features & EXTENDED_APDU != 0,
                    max_message: max.clamp(HEADER + 261, MAX_MESSAGE),
                });
            }
            _ => {}
        }
        at += len;
    }
    None
}

/// A CCID reader with a card (or a security key, which is both).
pub struct Reader<B: Bulk> {
    bulk: B,
    sequence: u8,
    descriptor: Descriptor,
}

/// A CCID answer: its type, status, error, chain parameter and data.
#[derive(Debug)]
struct Answer {
    kind: u8,
    status: u8,
    error: u8,
    chain: u8,
    data: Vec<u8>,
}

impl<B: Bulk> Reader<B> {
    pub fn new(bulk: B, descriptor: Descriptor) -> Self {
        Self {
            bulk,
            sequence: 0,
            descriptor,
        }
    }

    pub fn extended(&self) -> bool {
        self.descriptor.extended
    }

    /// Powers the card on; its answer to reset.
    pub fn power_on(&mut self) -> Result<Vec<u8>, String> {
        // bPowerSelect 0: the reader picks the voltage.
        let answer = self.exchange(POWER_ON, [0, 0, 0], &[])?;
        Ok(answer.data)
    }

    /// Powers the card off, as it's let go of.
    pub fn power_off(&mut self) {
        let _ = self.exchange(POWER_OFF, [0, 0, 0], &[]);
    }

    /// Sends a command APDU and gives back the card's answer with its status
    /// word. A command longer than one message is chained (wLevelParameter),
    /// as is an answer longer than one (bChainParameter).
    pub fn transmit(&mut self, apdu: &[u8]) -> Result<Vec<u8>, String> {
        let room = self.descriptor.max_message - HEADER;
        let mut answer = if apdu.len() <= room {
            self.exchange(XFR_BLOCK, [0, 0, 0], apdu)?
        } else {
            let parts: Vec<&[u8]> = apdu.chunks(room).collect();
            let mut last = None;
            for (i, part) in parts.iter().enumerate() {
                // 1 begins, 3 continues, 2 ends.
                let level: u16 = match i {
                    0 => 1,
                    _ if i + 1 == parts.len() => 2,
                    _ => 3,
                };
                let [lo, hi] = level.to_le_bytes();
                last = Some(self.exchange(XFR_BLOCK, [0, lo, hi], part)?);
            }
            last.ok_or_else(lost)?
        };
        let mut data = std::mem::take(&mut answer.data);
        let mut chain = answer.chain;
        let mut blocks = 1;
        // 1 begins and 3 continues an answer more blocks finish (2).
        while chain == 1 || chain == 3 {
            blocks += 1;
            if blocks > MAX_CHAINED {
                return Err(lost());
            }
            // An empty block with wLevelParameter 0x10 asks for the next.
            let next = self.exchange(XFR_BLOCK, [0, 0x10, 0], &[])?;
            data.extend_from_slice(&next.data);
            if data.len() > MAX_MESSAGE {
                return Err(lost());
            }
            chain = next.chain;
        }
        Ok(data)
    }

    fn exchange(&mut self, kind: u8, specific: [u8; 3], data: &[u8]) -> Result<Answer, String> {
        let sequence = self.sequence;
        self.sequence = self.sequence.wrapping_add(1);
        let mut message = Vec::with_capacity(HEADER + data.len());
        message.push(kind);
        message.extend_from_slice(&(data.len() as u32).to_le_bytes());
        // Slot 0: a key is one reader with one card.
        message.push(0);
        message.push(sequence);
        message.extend_from_slice(&specific);
        message.extend_from_slice(data);
        self.bulk.write(&message)?;
        let deadline = Instant::now() + ANSWER;
        loop {
            let answer = self.receive(deadline)?;
            // An answer to an earlier, abandoned message is passed over.
            if answer.0 != sequence {
                continue;
            }
            let answer = answer.1;
            if answer.kind != DATA_BLOCK && answer.kind != SLOT_STATUS {
                return Err(lost());
            }
            match answer.status >> 6 {
                0 => return Ok(answer),
                // Time extension: the card is still working (or waiting for
                // its touch).
                2 => continue,
                _ => return Err(failure(answer.status, answer.error)),
            }
        }
    }

    /// The next whole message: its sequence number, and the answer.
    fn receive(&mut self, deadline: Instant) -> Result<(u8, Answer), String> {
        let mut message: Vec<u8> = Vec::new();
        loop {
            let now = Instant::now();
            if now >= deadline {
                return Err(t!("security-keys-no-answer").into());
            }
            let wait = (deadline - now).min(Duration::from_secs(1));
            let Some(chunk) = self.bulk.read(wait)? else {
                continue;
            };
            message.extend_from_slice(&chunk);
            if message.len() < HEADER {
                continue;
            }
            let len = u32::from_le_bytes([message[1], message[2], message[3], message[4]]) as usize;
            if len > self.descriptor.max_message - HEADER {
                return Err(lost());
            }
            if message.len() < HEADER + len {
                continue;
            }
            message.truncate(HEADER + len);
            return Ok((
                message[6],
                Answer {
                    kind: message[0],
                    status: message[7],
                    error: message[8],
                    chain: message[9],
                    data: message.split_off(HEADER),
                },
            ));
        }
    }
}

fn lost() -> String {
    t!("security-keys-connection-lost").into()
}

/// A failed command's status as words: no card, or the reader's error.
fn failure(status: u8, error: u8) -> String {
    // bmICCStatus 2: no card in the reader.
    if status & 0x03 == 2 {
        return t!("security-keys-no-card-in-reader").into();
    }
    t!("security-keys-reader-error", code = format!("{error:#04x}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{cell::RefCell, collections::VecDeque};

    /// A reader answering from a script, noting what it was sent.
    #[derive(Default)]
    struct Scripted {
        answers: RefCell<VecDeque<Vec<u8>>>,
        sent: RefCell<Vec<Vec<u8>>>,
    }
    impl Bulk for &Scripted {
        fn write(&self, data: &[u8]) -> Result<(), String> {
            self.sent.borrow_mut().push(data.to_vec());
            Ok(())
        }
        fn read(&self, _: Duration) -> Result<Option<Vec<u8>>, String> {
            Ok(Some(
                self.answers.borrow_mut().pop_front().ok_or_else(lost)?,
            ))
        }
    }
    fn block(sequence: u8, status: u8, chain: u8, data: &[u8]) -> Vec<u8> {
        let mut m = vec![DATA_BLOCK];
        m.extend_from_slice(&(data.len() as u32).to_le_bytes());
        m.extend_from_slice(&[0, sequence, status, 0, chain]);
        m.extend_from_slice(data);
        m
    }
    const SHORT: Descriptor = Descriptor {
        extended: false,
        max_message: 271,
    };

    /// A YubiKey 5's configuration: the smart card interface (2) with its
    /// CCID descriptor after its endpoints, as YubiKeys put it.
    fn yubikey(features: u32) -> Vec<u8> {
        let mut raw = vec![9, 0x02, 0, 0, 3, 1, 0x80, 0xfa, 0x00];
        raw.extend_from_slice(&[9, 0x04, 0, 0, 1, 0x03, 0, 0, 0]);
        raw.extend_from_slice(&[7, 0x05, 0x81, 0x03, 8, 0, 10]);
        raw.extend_from_slice(&[9, 0x04, 2, 0, 2, 0x0b, 0, 0, 0]);
        raw.extend_from_slice(&[7, 0x05, 0x04, 0x02, 64, 0, 0]);
        raw.extend_from_slice(&[7, 0x05, 0x84, 0x02, 64, 0, 0]);
        let mut ccid = vec![0u8; CCID_DESCRIPTOR_LEN];
        ccid[0] = CCID_DESCRIPTOR_LEN as u8;
        ccid[1] = CCID_DESCRIPTOR;
        ccid[40..44].copy_from_slice(&features.to_le_bytes());
        ccid[44..48].copy_from_slice(&3072u32.to_le_bytes());
        raw.extend_from_slice(&ccid);
        raw
    }

    #[test]
    fn the_class_descriptor_says_how_apdus_go() {
        let d = descriptor(&yubikey(0x0004_0840), 2).unwrap();
        assert!(d.extended);
        assert_eq!(d.max_message, 3072);
        let short = descriptor(&yubikey(0x0002_0840), 2).unwrap();
        assert!(!short.extended);
        // A TPDU-level reader, and an interface that isn't a reader.
        assert_eq!(descriptor(&yubikey(0x0001_0840), 2), None);
        assert_eq!(descriptor(&yubikey(0x0004_0840), 0), None);
        // Cut short: nothing is read past the end.
        let raw = yubikey(0x0004_0840);
        assert_eq!(descriptor(&raw[..raw.len() - 3], 2), None);
    }

    #[test]
    fn an_apdu_is_framed_and_waits_through_time_extensions() {
        let key = Scripted::default();
        key.answers.borrow_mut().extend([
            block(0, 0, 0, b"\x3b\x8d"),
            // Waiting for a touch, then the answer split over two reads.
            block(1, 0x80, 0, &[]),
            block(1, 0, 0, b"\x01\x02\x90\x00")[..12].to_vec(),
            b"\x90\x00".to_vec(),
        ]);
        let mut reader = Reader::new(&key, SHORT);
        assert_eq!(reader.power_on().unwrap(), [0x3b, 0x8d]);
        assert_eq!(reader.transmit(&[0, 0xa4, 4, 0]).unwrap(), [1, 2, 0x90, 0]);
        let sent = key.sent.borrow();
        assert_eq!(sent[0][0], POWER_ON);
        assert_eq!(sent[1][..10], [XFR_BLOCK, 4, 0, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(sent[1][10..], [0, 0xa4, 4, 0]);
    }

    #[test]
    fn long_commands_and_answers_are_chained() {
        let key = Scripted::default();
        key.answers.borrow_mut().extend([
            block(0, 0, 0, &[]),
            block(1, 0, 1, &[7; 3]),
            block(2, 0, 2, b"\x08\x90\x00"),
        ]);
        let mut reader = Reader::new(&key, SHORT);
        let apdu = vec![5u8; 300];
        assert_eq!(reader.transmit(&apdu).unwrap(), [7, 7, 7, 8, 0x90, 0]);
        let sent = key.sent.borrow();
        // 261 bytes a message, then the rest; then a request for more.
        assert_eq!(sent[0][7..10], [0, 1, 0]);
        assert_eq!(sent[0].len(), 271);
        assert_eq!(sent[1][7..10], [0, 2, 0]);
        assert_eq!(sent[1].len(), 10 + 39);
        assert_eq!(sent[2][7..10], [0, 0x10, 0]);
    }

    #[test]
    fn a_failure_says_what_the_reader_said() {
        let key = Scripted::default();
        key.answers
            .borrow_mut()
            .extend([block(0, 0x42, 0, &[]), block(1, 0x41, 0, &[])]);
        let mut reader = Reader::new(&key, SHORT);
        assert_eq!(
            reader.transmit(&[0]).unwrap_err(),
            t!("security-keys-no-card-in-reader")
        );
        assert!(reader.transmit(&[0]).is_err());
        // An answer claiming more than the reader takes is refused.
        let key = Scripted::default();
        let mut huge = block(0, 0, 0, &[]);
        huge[1..5].copy_from_slice(&1_000_000u32.to_le_bytes());
        key.answers.borrow_mut().push_back(huge);
        assert!(Reader::new(&key, SHORT).transmit(&[0]).is_err());
    }
}
