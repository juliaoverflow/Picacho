//! Sending as a shared or another's mailbox (`Identity::delegation`):
//! Exchange's and Microsoft 365's Send As and Send on Behalf, and any
//! server that grants the like. Which headers and envelope such a message
//! has is `sync/smtp.rs`'s `build_to`; this says what the composer shows of
//! such an address, and turns a server's refusal into what to do about it.
use crate::manage::model::{Account, Delegation, Draft, Identity};

/// Most of an error's text looked through for a server's refusal: the
/// answers that say so are short, and an error's chain is bounded anyway.
const MAX_SCANNED: usize = 16 * 1024;

/// What servers answer when the mailbox signed in may not send as the
/// address in From: Exchange Online's SMTP (5.2.252 `SendAsDenied`, 5.7.60),
/// Exchange's EWS and Microsoft Graph (`ErrorSendAsDenied`), Graph and EWS
/// for Send on Behalf, and Gmail's API (`Delegation denied`).
const REFUSALS: &[&str] = &[
    "sendasdenied",
    "errorsendasdenied",
    "errorsendonbehalfdenied",
    "sendonbehalfdenied",
    "5.2.252",
    "5.7.60",
    "not allowed to send as",
    "does not have permissions to send as",
    "does not have the right to send mail on behalf",
    "delegation denied",
];

/// The address a draft is sent as, when it is a delegated one.
pub fn of<'a>(a: &'a Account, d: &Draft) -> Option<&'a Identity> {
    if !d.send_as.trim().is_empty() || d.identity.is_empty() {
        return None;
    }
    a.identity(&d.identity).filter(|i| i.delegated())
}

/// Whether an account can keep the copy of what a shared or another's
/// mailbox sends in that mailbox's own Sent Items: Microsoft Graph and
/// Exchange Web Services accounts, for an address sent through the
/// account (not an outgoing server of its own, which Picacho files the
/// copy of in the account's Sent).
pub fn can_copy_to_mailbox(a: &Account, i: &Identity) -> bool {
    i.delegated() && i.smtp.is_none() && (a.graph() || (a.ews() && !a.activesync()))
}

/// The mailbox whose own Sent Items is to keep the copy of `d`, where its
/// address is set to and the account can.
pub fn copy_to<'a>(a: &'a Account, d: &Draft) -> Option<&'a str> {
    of(a, d)
        .filter(|i| i.copy_to_mailbox && can_copy_to_mailbox(a, i))
        .map(|i| i.email.trim())
}

/// Whether a Graph account's sign-in covers sending from shared mailboxes
/// (`oauth::GRAPH_SEND_SHARED` and `GRAPH_MAIL_SHARED`, among the extra
/// scopes it was given).
pub fn graph_shared_granted(extra_scopes: &str) -> bool {
    let given: Vec<&str> = extra_scopes.split_whitespace().collect();
    [
        crate::sync::oauth::GRAPH_SEND_SHARED,
        crate::sync::oauth::GRAPH_MAIL_SHARED,
    ]
    .iter()
    .all(|s| given.contains(s))
}

/// Microsoft Graph's codes for a shared mailbox the account can't reach
/// (no access to it, or none such): nothing was sent, and the message can
/// go from the account's own mailbox.
const GRAPH_SHARED_REFUSED: &[&str] = &[
    "ErrorAccessDenied",
    "ErrorNonExistentMailbox",
    "MailboxNotEnabledForRESTAPI",
    "ErrorInvalidUser",
    "ResourceNotFound",
];

/// Whether a Graph error is the shared mailbox being out of reach (its
/// code is one of `GRAPH_SHARED_REFUSED`, or the mailbox isn't found), not
/// a refusal to send as it.
pub fn shared_unreachable(e: &anyhow::Error) -> bool {
    if refused(e) {
        return false;
    }
    crate::sync::rest::not_found(e)
        || crate::sync::rest::refused_code(e).is_some_and(|code| {
            GRAPH_SHARED_REFUSED
                .iter()
                .any(|c| c.eq_ignore_ascii_case(code))
        })
}

/// Whether an error is a server's refusal to let the mailbox send as
/// another (`REFUSALS`).
pub fn refused(e: &anyhow::Error) -> bool {
    mentions(e, REFUSALS)
}

/// Whether an error's text (its chain, up to `MAX_SCANNED`) mentions any
/// of `needles` (lowercase), letters' case aside.
pub fn mentions(e: &anyhow::Error, needles: &[&str]) -> bool {
    let mut text = format!("{e:#}");
    if text.len() > MAX_SCANNED {
        let mut end = MAX_SCANNED;
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        text.truncate(end);
    }
    let text = text.to_lowercase();
    needles.iter().any(|r| text.contains(r))
}

/// The server wouldn't let `account` send as `mailbox`: what permission to
/// ask its administrator for. The server's own answer stays in the chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Denied {
    pub account: String,
    pub mailbox: String,
    pub delegation: Delegation,
}
impl std::fmt::Display for Denied {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (account, mailbox) = (self.account.clone(), self.mailbox.clone());
        f.write_str(&match self.delegation {
            Delegation::OnBehalf => t!(
                "manage-delegation-on-behalf-denied",
                account = account,
                mailbox = mailbox
            ),
            _ => t!(
                "manage-delegation-send-as-denied",
                account = account,
                mailbox = mailbox
            ),
        })
    }
}
impl std::error::Error for Denied {}

/// `e`, said as what to do about it where it is a server's refusal to let
/// the account send as the delegated mailbox the draft is from; any other
/// error as it is.
pub fn explain(a: &Account, d: &Draft, e: anyhow::Error) -> anyhow::Error {
    match of(a, d) {
        // A refused plus address (`subaddress::Refused`) is said as that.
        Some(i)
            if e.downcast_ref::<Denied>().is_none()
                && e.downcast_ref::<crate::manage::subaddress::Refused>()
                    .is_none()
                && refused(&e) =>
        {
            e.context(Denied {
                account: a.email.clone(),
                mailbox: i.email.trim().to_owned(),
                delegation: i.delegation,
            })
        }
        _ => e,
    }
}

/// What the composer says of a delegated address, beside it in the From
/// menu: whose mailbox it is and how it is sent.
pub fn caption(a: &Account, i: &Identity) -> String {
    let you = if a.name.trim().is_empty() {
        a.email.clone()
    } else {
        a.name.trim().to_owned()
    };
    match i.delegation {
        Delegation::Own => String::new(),
        Delegation::SendAs => t!("manage-delegation-send-as-caption", email = a.email.clone()),
        Delegation::OnBehalf => t!("manage-delegation-on-behalf-caption", name = you),
    }
}

/// How the From line reads for a delegated address: `Sales <sales@…>`
/// for Send As; `You on behalf of Sales <sales@…>` for Send on Behalf, as
/// recipients' apps show it.
pub fn from_line(a: &Account, i: &Identity, shown: &str) -> String {
    let name = i.name.trim();
    let mailbox = if name.is_empty() || name.eq_ignore_ascii_case(shown) {
        shown.to_owned()
    } else {
        format!("{name} <{shown}>")
    };
    match i.delegation {
        Delegation::OnBehalf => {
            let you = if a.name.trim().is_empty() {
                a.email.clone()
            } else {
                a.name.trim().to_owned()
            };
            t!(
                "manage-delegation-on-behalf-line",
                name = you,
                mailbox = mailbox
            )
        }
        _ => mailbox,
    }
}

#[cfg(test)]
#[path = "delegation_tests.rs"]
mod tests;
