//! Warnings about senders passing for someone else
//! (`manage::impersonation`): a banner above the message in the reader,
//! on desktops and phones alike, and a line under the sender in a
//! message's own window.
//!
//! Who the person knows is read in the background when a message is first
//! read, and again once it is `FAMILIAR_MAX_AGE` old or the VIPs change;
//! until then nothing is flagged. Each message is checked once against it
//! (`SenderChecks::verdicts`), not on every frame. A sender the person
//! trusts from the banner isn't questioned again; Settings → Reading turns
//! the warnings off and lists the trusted senders.
use super::*;
use crate::manage::impersonation::{Familiar, Impersonation, Likeness};
use std::cell::RefCell;

#[path = "device_codes.rs"]
mod device_codes;

const WARN_PREFERENCE: &str = "sender_warnings";
const TRUSTED_PREFERENCE: &str = "trusted_senders";
/// Senders kept as trusted; the oldest go first past it.
pub(super) const MAX_TRUSTED_SENDERS: usize = 1_000;
/// How long who the person knows is used before it is read again.
const FAMILIAR_MAX_AGE: std::time::Duration = std::time::Duration::from_secs(10 * 60);
/// Verdicts kept; all are forgotten past it (each is quick to make again).
const MAX_VERDICTS: usize = 2_000;

/// What was found of one message.
#[derive(Clone, Default)]
struct Verdict {
    /// What makes its sender pass for someone else.
    sender: Option<Impersonation>,
    /// The writer it names (RFC 9057's Author) goes by a known person's
    /// name, from an address that isn't theirs: From's.
    author: Option<Impersonation>,
}

pub(super) struct SenderChecks {
    /// Senders who could pass for someone else are pointed out (Settings).
    pub(super) warn: bool,
    /// Addresses trusted from the warning, lowercase, oldest first.
    pub(super) trusted: Vec<String>,
    familiar: Option<Familiar>,
    /// When `familiar` was read, and with which VIPs.
    read_at: Option<std::time::Instant>,
    read_with: Vec<String>,
    reading: bool,
    /// Each message's verdict, by id, made once against `familiar`.
    verdicts: RefCell<HashMap<String, Verdict>>,
    device_codes: device_codes::DeviceCodes,
}

impl SenderChecks {
    pub(super) fn load(store: &Store) -> Self {
        let trusted = store
            .preference(TRUSTED_PREFERENCE)
            .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
            .unwrap_or_default();
        Self {
            warn: store.preference(WARN_PREFERENCE).as_deref() != Some("false"),
            trusted: trusted_list(trusted),
            familiar: None,
            read_at: None,
            read_with: Vec::new(),
            reading: false,
            verdicts: RefCell::default(),
            device_codes: Default::default(),
        }
    }

    /// Whether who the person knows needs reading (again), with `vips`.
    pub(super) fn stale(&self, vips: &[String]) -> bool {
        self.warn
            && !self.reading
            && (self.read_at.is_none_or(|t| t.elapsed() >= FAMILIAR_MAX_AGE)
                || self.read_with != vips)
    }

    /// What makes `m`'s sender pass for someone else, if anything. A
    /// message no mailing list seems to have sent on is judged by the
    /// writer it names too: a list's From speaks for its writers, as in
    /// "Ana via Team".
    pub(super) fn verdict(&self, m: &Mail) -> Option<Impersonation> {
        let found = self.checked(m)?;
        found
            .sender
            .or(found.author.filter(|_| !m.sent_by_its_list()))
    }

    /// Whether the writer `m` names was checked and passes for no one else.
    pub(super) fn author_clear(&self, m: &Mail) -> bool {
        self.checked(m)
            .is_some_and(|v| v.sender.is_none() && v.author.is_none())
    }

    /// Both checks of `m`; `None` where nothing is checked (yet).
    fn checked(&self, m: &Mail) -> Option<Verdict> {
        if !self.warn || matches!(m.folder, Folder::Sent | Folder::Drafts) || m.pending {
            return None;
        }
        let familiar = self.familiar.as_ref()?;
        if let Some(found) = self.verdicts.borrow().get(&m.id) {
            return Some(found.clone());
        }
        let address = crate::manage::categories::addresses_in(&m.from)
            .last()
            .unwrap_or_default();
        let found = if self.trusted.contains(&address) {
            Verdict::default()
        } else {
            Verdict {
                sender: familiar.check(&m.sender, &m.from),
                author: m
                    .other_authors()
                    .iter()
                    .find_map(|a| familiar.check_author(&a.name, &m.from)),
            }
        };
        let mut verdicts = self.verdicts.borrow_mut();
        if verdicts.len() >= MAX_VERDICTS {
            verdicts.clear();
        }
        verdicts.insert(m.id.clone(), found.clone());
        Some(found)
    }
}

/// `list` as kept: lowercase addresses, once each, the newest
/// `MAX_TRUSTED_SENDERS`.
fn trusted_list(list: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for address in list {
        let address = address.trim().to_lowercase();
        if address.contains('@') && address.len() <= 320 && !out.contains(&address) {
            out.push(address);
        }
    }
    let extra = out.len().saturating_sub(MAX_TRUSTED_SENDERS);
    out.drain(..extra);
    out
}

/// What the warning says about `found`.
pub(super) fn describe(found: &Impersonation) -> String {
    match found {
        Impersonation::Name {
            name,
            usual,
            address,
        } => t!(
            "links-sender-borrows-a-name",
            name = name.clone(),
            usual = usual.clone(),
            address = address.clone()
        ),
        Impersonation::Domain { domain, like, how } => {
            let (domain, like) = (domain.clone(), like.clone());
            match how {
                Likeness::Letters => {
                    t!(
                        "links-sender-domain-look-alike-letters",
                        domain = domain,
                        like = like
                    )
                }
                Likeness::Spelling => {
                    t!(
                        "links-sender-domain-spelled-almost-like",
                        domain = domain,
                        like = like
                    )
                }
                Likeness::Extended => {
                    t!("links-sender-domain-adds-to", domain = domain, like = like)
                }
            }
        }
    }
}

/// The address `found` is about: the one the message is from.
fn flagged_address(m: &Mail) -> String {
    crate::manage::categories::addresses_in(&m.from)
        .last()
        .unwrap_or_default()
}

impl MailApp {
    /// What makes `m`'s sender pass for someone else, as the reader warns.
    pub(super) fn sender_impersonation(&self, m: &Mail) -> Option<Impersonation> {
        self.sender_checks.verdict(m)
    }

    /// Reads who the person knows in the background, where it is missing
    /// or old (see the module's comment).
    pub(super) fn read_familiar(&mut self, cx: &mut Context<Self>) {
        if !self.sender_checks.stale(&self.control.vips) {
            return;
        }
        self.sender_checks.reading = true;
        let vips = self.control.vips.clone();
        let backend = self.backend.clone();
        cx.spawn(async move |this, cx| {
            let read_with = vips.clone();
            let read = cx
                .background_executor()
                .spawn(async move {
                    let accounts = backend.store.accounts()?;
                    Familiar::load(&backend, &accounts, &vips)
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                let checks = &mut this.sender_checks;
                checks.reading = false;
                checks.read_at = Some(std::time::Instant::now());
                checks.read_with = read_with;
                match read {
                    Ok(familiar) => {
                        checks.familiar = Some(familiar);
                        checks.verdicts.borrow_mut().clear();
                        cx.notify();
                    }
                    Err(e) => {
                        eprintln!("Picacho: couldn't read who you correspond with: {e:#}");
                    }
                }
            });
        })
        .detach();
    }

    /// Above a message whose sender could pass for someone else: what
    /// gives it away, trusting the sender, and the way to Spam.
    pub(super) fn impersonation_banner(&self, m: &Mail, cx: &Context<Self>) -> Option<AnyElement> {
        let found = self.sender_impersonation(m)?;
        let address = flagged_address(m);
        let mut actions = vec![
            self.button(
                "impersonation-trust",
                t!("links-trust-sender"),
                "",
                Action::TrustSender(address),
                false,
                cx,
            )
            .into_any_element(),
        ];
        if m.folder != Folder::Junk {
            actions.push(
                self.button(
                    "impersonation-spam",
                    t!("reader-move-to-spam"),
                    "spam",
                    Action::Apply(vec![m.id.clone()], Change::Move(Folder::Junk)),
                    false,
                    cx,
                )
                .into_any_element(),
            );
        }
        Some(
            self.banner(
                "impersonation-banner",
                "warning",
                BannerStyle::Hued(Hue::Amber),
                describe(&found),
                actions,
            )
            .into_any_element(),
        )
    }

    pub(super) fn set_sender_warnings(&mut self, on: bool, cx: &mut Context<Self>) {
        self.sender_checks.warn = on;
        self.sender_checks.verdicts.borrow_mut().clear();
        self.backend
            .store
            .set_preference_soon(WARN_PREFERENCE, if on { "true" } else { "false" });
        cx.notify();
    }

    /// Mail from `address` isn't questioned again.
    pub(super) fn trust_sender(&mut self, address: &str, cx: &mut Context<Self>) {
        let address = address.trim().to_lowercase();
        if !address.contains('@') {
            return;
        }
        let mut list = std::mem::take(&mut self.sender_checks.trusted);
        list.retain(|a| *a != address);
        list.push(address.clone());
        self.sender_checks.trusted = trusted_list(list);
        self.save_trusted_senders();
        self.notice(
            t!(
                "links-mail-from-address-wont-be-questioned",
                address = address
            ),
            false,
            cx,
        );
        cx.notify();
    }

    pub(super) fn untrust_sender(&mut self, address: &str, cx: &mut Context<Self>) {
        self.sender_checks.trusted.retain(|a| a != address);
        self.save_trusted_senders();
        cx.notify();
    }

    fn save_trusted_senders(&self) {
        self.sender_checks.verdicts.borrow_mut().clear();
        if let Ok(json) = serde_json::to_string(&self.sender_checks.trusted) {
            self.backend
                .store
                .set_preference_soon(TRUSTED_PREFERENCE, &json);
        }
    }

    /// Settings → Reading's rows: the switch, and the senders trusted.
    pub(super) fn sender_warning_rows(&self, rows: Rows, cx: &Context<Self>) -> Rows {
        let c = self.colors();
        let checks = &self.sender_checks;
        let warn = self
            .switch(
                "sender-warnings".into(),
                checks.warn,
                Action::SetSenderWarnings(!checks.warn),
                cx,
            )
            .debug_selector(|| "sender-warnings".into());
        rows.row(self.toggle_row(
            t!("settings-warn-about-look-alike-senders"),
            t!("settings-warn-about-look-alike-senders-caption"),
            warn,
        ))
        .when(!checks.trusted.is_empty(), |d| {
            let parent = t!("settings-warn-about-look-alike-senders");
            self.shown_with(d, checks.warn, parent, |d| {
                d.row(self.setting(
                    t!("settings-trusted-senders"),
                    t!("settings-trusted-senders-caption"),
                    div().flex().flex_col().gap_2().children(
                        checks.trusted.iter().enumerate().map(|(i, address)| {
                            div()
                                .flex()
                                .items_center()
                                .gap_3()
                                .child(icon_el("shield", 16., c.muted))
                                .child(div().flex_1().min_w_0().truncate().child(address.clone()))
                                .child(self.button(
                                    format!("untrust-sender-{i}"),
                                    t!("settings-remove"),
                                    "",
                                    Action::UntrustSender(address.clone()),
                                    false,
                                    cx,
                                ))
                        }),
                    ),
                ))
            })
        })
    }
}
