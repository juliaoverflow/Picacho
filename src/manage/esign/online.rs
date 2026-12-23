//! What Check Online may do: certificates name any addresses, of any
//! number of servers, and some never answer. No request is begun once the
//! time is up, and none is made twice.
use super::lists;
use crate::manage::smime::revocation::RevocationFetcher;
use anyhow::{Result, bail};
use std::cell::RefCell;
use std::collections::HashSet;
use std::time::Duration;
use web_time::Instant;

/// How long requests are begun for, all of a document's signatures
/// together. Each has a timeout of its own (`HttpFetcher`).
pub(super) const MOST: Duration = Duration::from_secs(60);

pub(super) struct Asking<'a> {
    issuers: &'a dyn RevocationFetcher,
    lists: &'a dyn lists::Fetch,
    until: Instant,
    /// Addresses that gave nothing.
    failed: RefCell<HashSet<String>>,
}

impl<'a> Asking<'a> {
    pub fn new(
        issuers: &'a dyn RevocationFetcher,
        lists: &'a dyn lists::Fetch,
        most: Duration,
    ) -> Self {
        Self {
            issuers,
            lists,
            until: Instant::now() + most,
            failed: RefCell::default(),
        }
    }
    fn ask(&self, url: &str, get: impl FnOnce() -> Result<Vec<u8>>) -> Result<Vec<u8>> {
        // Neither is shown: the certificate or list is said to be unknown.
        if Instant::now() >= self.until {
            bail!("out of time");
        }
        if self.failed.borrow().contains(url) {
            bail!("asked before");
        }
        let answer = get();
        if answer.is_err() {
            self.failed.borrow_mut().insert(url.to_owned());
        }
        answer
    }
}

impl RevocationFetcher for Asking<'_> {
    fn get(&self, url: &str) -> Result<Vec<u8>> {
        self.ask(url, || self.issuers.get(url))
    }
    fn post_ocsp(&self, url: &str, der: &[u8]) -> Result<Vec<u8>> {
        self.ask(url, || self.issuers.post_ocsp(url, der))
    }
}

impl lists::Fetch for Asking<'_> {
    fn list(&self, url: &str) -> Result<Vec<u8>> {
        self.ask(url, || self.lists.list(url))
    }
}
