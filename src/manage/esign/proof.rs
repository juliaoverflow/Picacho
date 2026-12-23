//! Whether a certificate was good when it was used, as ETSI EN 319 102-1
//! works it out: with what issuers say now, and with the certificates,
//! lists and OCSP answers a file carries, each taken only from who may say
//! so and only for a time it is shown to be from.
//!
//! What shows it is a timestamp over it (a proof of existence, §5.6.2.3),
//! itself judged the same way, the newest first: each may be shown to be
//! from before its own authority's certificate ended or was revoked by the
//! one after it.
use super::{Revocation, Sources, Stamp, named, trusted_list};
use crate::manage::smime::document;
use crate::manage::smime::evidence::{Answer, Evidence, Recorder, SLACK, Stamps, Word};
use crate::manage::smime::no_rev_avail;
use crate::manage::smime::revocation::{self, RevocationFetcher, Status};
use openssl::x509::X509;
use std::cell::RefCell;
use std::collections::HashMap;

/// The longest chain asked about: past it, nothing is known.
const MAX_CHAIN: usize = 8;

/// A word and when it is shown to be from: now, where nothing shows it.
#[derive(Clone, Copy)]
struct Heard {
    word: Word,
    by: i64,
}

/// What was said of one certificate.
#[derive(Clone, Default)]
struct Said {
    words: Vec<Heard>,
    /// Said by those asked now, without a word that says when.
    revoked: bool,
    /// Its issuer publishes none (RFC 9608).
    unpublished: bool,
    /// Why nothing was, where someone was asked.
    why: String,
}

/// A certificate and its issuer, in DER.
type Issued = (Vec<u8>, Vec<u8>);

pub(super) struct Proof<'a> {
    evidence: &'a Evidence,
    sources: &'a Sources<'a>,
    /// All the certificates the file has.
    pool: Vec<X509>,
    /// When each timestamp is from, where it counts.
    times: Vec<Option<i64>>,
    /// What was said of a certificate, by it and its issuer: asked once.
    said: RefCell<HashMap<Issued, Said>>,
}

impl<'a> Proof<'a> {
    pub fn new(evidence: &'a Evidence, sources: &'a Sources<'a>) -> Self {
        Self {
            pool: evidence.pool(),
            times: vec![None; evidence.stamps.len()],
            evidence,
            sources,
            said: RefCell::default(),
        }
    }

    /// The earliest any of `stamps` that counts shows what it is over to be
    /// from; now, where none does.
    fn shown(&self, stamps: Stamps) -> i64 {
        (0..self.times.len())
            .filter(|i| stamps >> i & 1 == 1)
            .filter_map(|i| self.times[i])
            .min()
            .unwrap_or(self.sources.now)
    }

    /// Judges the timestamps, those over others first (§5.6.3.4 step 5),
    /// and gives those over the signature.
    pub fn stamps(&mut self) -> Vec<Stamp> {
        let count = self.evidence.stamps.len();
        let mut judged: Stamps = 0;
        let mut out = Vec::new();
        for _ in 0..count {
            let ready = (0..count)
                .filter(|i| judged >> i & 1 == 0)
                // One that says it is under itself, or under each other,
                // can't be: whichever is left goes by what is known.
                .min_by_key(|i| (self.evidence.stamps[*i].within & !judged).count_ones());
            let Some(i) = ready else { break };
            judged |= 1 << i;
            let Some(stamp) = self.stamp(i) else {
                continue;
            };
            if stamp.proven {
                self.times[i] = Some(stamp.at);
            }
            if self.evidence.signature >> i & 1 == 1 {
                out.push(stamp);
            }
        }
        out
    }

    /// What a timestamp comes to: proven where its authority is vouched
    /// for, by this device or its country's list, and its certificate was
    /// good at a time the timestamp is shown to be from.
    fn stamp(&self, i: usize) -> Option<Stamp> {
        let kept = &self.evidence.stamps[i];
        let found = kept.read.as_ref()?;
        let sources = self.sources;
        let certificate = &found.certificate;
        let shown = self.shown(kept.within);
        let list = trusted_list::country_of_subject(certificate).and_then(|c| {
            sources
                .lists
                .country(&c, sources.lists_fetcher, sources.now)
                .ok()
        });
        // TS 119 615 PRO-4.7.4-06: it was the same when it was made and
        // when it is judged.
        let at = |at| {
            list.as_ref()
                .and_then(|l| l.timestamps(certificate, &self.pool, at))
        };
        let listed = at(found.at).filter(|_| at(shown).is_some());
        let by = listed
            .as_ref()
            .map_or_else(|| named(certificate.subject_name()), |(n, _)| n.clone());
        // The list's word on this very certificate is all there is to ask.
        let itself = listed.as_ref().is_some_and(|(_, chain)| chain.len() == 1);
        let chain = listed
            .map(|(_, chain)| chain)
            .or_else(|| document::trusted_chain(certificate, &self.pool, found.at));
        let proven = found.at <= shown + SLACK
            && match chain.as_deref() {
                None => false,
                Some(chain) if document::weak(certificate, chain) => false,
                Some(chain) => {
                    itself
                        || (document::valid_at(certificate, shown)
                            // This device trusts it as it is.
                            && (chain.len() == 1 || self.revocation(chain, shown).settled()))
                }
            };
        Some(Stamp {
            at: found.at,
            by,
            proven,
        })
    }

    /// Whether the certificate `chain` begins with, or an authority above
    /// it, had been revoked at `at`, when what it signed is shown to be
    /// from. `chain` is the one that was verified, and ends with the
    /// authority trusted, which isn't asked about. Settled only where the
    /// issuer of each one before it said so. Without a chain nobody is
    /// asked: whatever an authority nobody vouches for says of its
    /// certificates is worth nothing.
    pub fn revocation(&self, chain: &[X509], at: i64) -> Revocation {
        let sources = self.sources;
        let unknown = |why: String| match sources.fetcher {
            Some(_) => Revocation::Unknown(why),
            None => Revocation::NotAsked,
        };
        let Some(certificate) = chain.first() else {
            return unknown(String::new());
        };
        if sources
            .added
            .as_ref()
            .is_some_and(|crls| document::revoked_by(certificate, chain, crls))
        {
            return Revocation::Revoked;
        }
        if chain.len() < 2 || chain.len() > MAX_CHAIN {
            return unknown(String::new());
        }
        let mut chain: Vec<(&X509, Said)> = chain
            .windows(2)
            .filter_map(|pair| match pair {
                [subject, issuer] => Some((subject, self.said(subject, issuer))),
                _ => None,
            })
            .collect();
        if chain.iter().any(|(_, said)| said.revoked) {
            return Revocation::Revoked;
        }
        let unpublished = chain.iter().any(|(_, said)| said.unpublished);
        chain.retain(|(_, said)| !said.unpublished);
        let revoked = chain
            .iter()
            .flat_map(|(_, said)| &said.words)
            .filter_map(|h| h.word.revoked)
            .min();
        if revoked.is_some_and(|when| when <= at) {
            return Revocation::Revoked;
        }
        let slid = self.slid(&chain);
        if slid.is_some_and(|control| at <= control) || self.stood(&chain, at) {
            return match revoked {
                Some(when) => Revocation::RevokedLater(when),
                None if unpublished => Revocation::NotPublished,
                None if slid == Some(sources.now) => Revocation::Good,
                None => Revocation::GoodThen,
            };
        }
        unknown(
            chain
                .into_iter()
                .map(|(_, said)| said.why)
                .find(|why| !why.is_empty())
                .unwrap_or_default(),
        )
    }

    /// §5.6.2.2, the validation time sliding process: from now back to the
    /// last time the whole chain, the topmost first, is known to have been
    /// good. `None` where some certificate has nothing said of it that is
    /// shown to be from before that.
    fn slid(&self, chain: &[(&X509, Said)]) -> Option<i64> {
        let now = self.sources.now;
        let mut control = now;
        for (certificate, said) in chain.iter().rev() {
            let slack = if control == now { SLACK } else { 0 };
            if self.certificate_shown(certificate) > control {
                return None;
            }
            // (a), and §5.6.2.4.4 (1): said by who could still say so.
            let usable: Vec<Word> = said
                .words
                .iter()
                .filter(|h| h.word.issued <= control + slack && h.by <= control)
                .filter(|h| h.by <= h.word.signer_ends)
                .map(|h| h.word)
                .collect();
            let latest = usable.iter().max_by_key(|w| w.issued)?;
            if let Some(revoked) = usable.iter().filter_map(|w| w.revoked).min() {
                control = control.min(revoked);
            } else if control >= latest.until {
                control = control.min(latest.issued);
            }
        }
        Some(control)
    }

    /// §5.5.4 steps 4 and 6: at `at` the latest word on each certificate
    /// was current, or came later, and those above the signer's haven't
    /// ended, so nothing more need show the words to be old.
    fn stood(&self, chain: &[(&X509, Said)], at: i64) -> bool {
        let now = self.sources.now;
        !chain.is_empty()
            && chain.iter().enumerate().all(|(i, (certificate, said))| {
                let usable: Vec<Word> = said
                    .words
                    .iter()
                    .filter(|h| h.word.issued <= now + SLACK && h.by <= h.word.signer_ends)
                    .map(|h| h.word)
                    .collect();
                let latest = usable.iter().max_by_key(|w| w.issued);
                (i == 0 || document::valid_at(certificate, now))
                    && latest.is_some_and(|w| at < w.until || at <= w.issued)
                    && usable
                        .iter()
                        .filter_map(|w| w.revoked)
                        .all(|revoked| at < revoked)
            })
    }

    /// When a certificate is shown to be from.
    fn certificate_shown(&self, certificate: &X509) -> i64 {
        self.evidence
            .certificates
            .iter()
            .filter(|(c, _)| c == certificate)
            .map(|(_, stamps)| self.shown(*stamps))
            .min()
            .unwrap_or(self.sources.now)
    }

    /// What is said of `certificate`, `issuer`'s: by what the file carries,
    /// and by its issuer, asked where someone may be, else as kept.
    fn said(&self, certificate: &X509, issuer: &X509) -> Said {
        let mut out = self.asked(certificate, issuer);
        if out.unpublished {
            return out;
        }
        for (answer, stamps) in &self.evidence.answers {
            if !answer.may_be_by(issuer) {
                continue;
            }
            // Each is read through: a file can have many long lists, and
            // many timestamps to check with them.
            let Some(left) = self.sources.work.get().checked_sub(answer.size()) else {
                break;
            };
            self.sources.work.set(left);
            let by = self.shown(*stamps);
            let words = answer.words(certificate, issuer, &self.pool);
            out.words
                .extend(words.into_iter().map(|word| Heard { word, by }));
        }
        out
    }

    fn asked(&self, certificate: &X509, issuer: &X509) -> Said {
        let key = |c: &X509| c.to_der().unwrap_or_default();
        let key = (key(certificate), key(issuer));
        if let Some(said) = self.said.borrow().get(&key) {
            return said.clone();
        }
        let sources = self.sources;
        let mut out = Said {
            unpublished: no_rev_avail::skips_revocation(certificate),
            ..Said::default()
        };
        if !out.unpublished {
            let recorder = sources.fetcher.map(Recorder::new);
            let status = revocation::status(
                certificate,
                issuer,
                &sources.crls,
                recorder.as_ref().map(|r| r as &dyn RevocationFetcher),
                sources.now,
            );
            let mut heard = recorder.map(Recorder::heard).unwrap_or_default();
            heard.extend(
                revocation::crl_urls(certificate)
                    .iter()
                    .filter_map(|url| sources.crls.fresh(url, issuer, sources.now))
                    .map(Answer::of),
            );
            let words = heard
                .iter()
                .flat_map(|answer| answer.words(certificate, issuer, &self.pool));
            out.words = words
                .map(|word| Heard {
                    word,
                    by: sources.now,
                })
                .collect();
            out.revoked =
                status == Status::Revoked && out.words.iter().all(|h| h.word.revoked.is_none());
            if let Status::Unknown(why) = status {
                out.why = why;
            }
        }
        self.said.borrow_mut().insert(key, out.clone());
        out
    }
}
