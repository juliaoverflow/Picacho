//! Who a message says wrote it (RFC 9057's Author), where that is someone
//! other than From names: a mailing list that sends with its own address in
//! From keeps the writer there.
//!
//! Anyone can write the field and nothing vouches for it, so it is only
//! shown, always beside From's own address. Checks of the sender (DKIM,
//! DMARC, BIMI), the junk filter, VIPs, the Screener, contacts, blocking,
//! encryption keys and whom a reply goes to all stay with From.
use crate::manage::model::{Account, Draft, Mail};
use crate::manage::shared_str::SharedStr;
use serde::{Deserialize, Serialize};

pub const HEADER: &str = "Author";
/// The longest field value read.
const MAX_VALUE: usize = 4096;
/// The most writers one message names; a field with more is ignored.
const MAX_AUTHORS: usize = 10;
/// The longest address (RFC 5321 §4.5.3.1).
const MAX_ADDRESS: usize = 320;

/// One mailbox of the field. `name` is empty where it gave none.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Author {
    #[serde(default)]
    pub name: SharedStr,
    pub address: SharedStr,
}

impl Author {
    /// Its name and address.
    pub fn full(&self) -> String {
        if self.name.is_empty() {
            self.address.to_string()
        } else {
            format!("{} <{}>", self.name, self.address)
        }
    }
}

/// The writers a message's Author fields name, from their undecoded values.
/// None where there is more than one field, or anything in it isn't a
/// mailbox: part of a field no one can vouch for is worth nothing.
pub fn parse<T: AsRef<[u8]>>(values: &[T]) -> Vec<Author> {
    let [value] = values else {
        return Vec::new();
    };
    let value = value.as_ref();
    if value.len() > MAX_VALUE {
        return Vec::new();
    }
    let field = [b"Author: ".as_slice(), value].concat();
    let Ok((header, _)) = mailparse::parse_header(&field) else {
        return Vec::new();
    };
    let Ok(list) = mailparse::addrparse_header(&header) else {
        return Vec::new();
    };
    if list.is_empty() || list.len() > MAX_AUTHORS {
        return Vec::new();
    }
    list.iter()
        .map(|entry| match entry {
            mailparse::MailAddr::Single(s) => {
                let address = s.addr.trim();
                let plain = address.len() <= MAX_ADDRESS
                    && address
                        .rsplit_once('@')
                        .is_some_and(|(local, domain)| !local.is_empty() && !domain.is_empty())
                    && !address
                        .chars()
                        .any(|c| c.is_control() || c.is_whitespace() || "<>,;\"".contains(c));
                plain.then(|| Author {
                    name: crate::sync::mime::shown_name(s.display_name.as_deref().unwrap_or(""))
                        .chars()
                        .filter(|c| !c.is_control())
                        .collect::<String>()
                        .trim()
                        .into(),
                    address: address.into(),
                })
            }
            mailparse::MailAddr::Group(_) => None,
        })
        .collect::<Option<Vec<_>>>()
        .unwrap_or_default()
}

/// The domain registered under a public suffix that `name` is under.
fn registered(name: &str) -> Option<String> {
    let name = name.trim().trim_end_matches('.').to_ascii_lowercase();
    psl::domain_str(&name).map(str::to_owned)
}

impl Mail {
    /// Those it says wrote it, where From's address isn't among them.
    pub fn other_authors(&self) -> &[Author] {
        let from = self.from.trim();
        if from.is_empty()
            || self
                .authors()
                .iter()
                .any(|a| a.address.eq_ignore_ascii_case(from))
        {
            return &[];
        }
        self.authors()
    }
    /// Whether it reads as sent on by a mailing list with the list's own
    /// address in From: its List-Id is of From's domain, or its List-Post
    /// is From's address. Whoever sends a message writes these too, so
    /// this says what the message looks like, not that it's true.
    pub fn sent_by_its_list(&self) -> bool {
        if self.list_id().is_empty() {
            return false;
        }
        let from = self.from.trim();
        let posts = crate::manage::list_headers::post_address(self.list_links());
        if posts.is_some_and(|p| p.split(", ").any(|p| p.eq_ignore_ascii_case(from))) {
            return true;
        }
        from.rsplit_once('@')
            .and_then(|(_, domain)| registered(domain))
            .is_some_and(|d| Some(d) == registered(self.list_id()))
    }
}

impl super::backend::Backend {
    /// Whether `d` goes to a mailing list the account `a` gets mail from:
    /// the one it answers, or one whose recent mail names a recipient as
    /// its List-Post address. Such a list may put its own address in From,
    /// so what is sent to it says in Author who wrote it (RFC 9057).
    pub(super) fn writes_to_list(&self, a: &Account, d: &Draft) -> bool {
        let to: Vec<String> = [&d.to, &d.cc]
            .into_iter()
            .filter_map(|list| crate::sync::smtp::recipients(list).ok())
            .flatten()
            .map(|(_, address)| address.trim().to_lowercase())
            .collect();
        self.store.has_list_among(&a.id, &to).unwrap_or(false)
    }
}

#[cfg(test)]
#[path = "author_tests.rs"]
mod tests;
