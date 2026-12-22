//! Recipient rules' encryption, enforced as mail is sent
//! (`compose_rules`): whatever made the draft, a message to someone a rule
//! requires encrypting goes encrypted, with the kind it names, or not at
//! all; mail Picacho sends as it is (invitations and their answers, read
//! receipts) is encrypted to them as well, and redirects go as encrypted
//! attachments. The composer says all this
//! first; this is what holds when it didn't (an automatic reply, a
//! message scheduled before the rule, a key that expired meanwhile).
use super::*;
use crate::manage::compose_rules::{self, Matcher, Method, Sender};

impl Backend {
    /// The recipient rules and the organization's domains, as Settings →
    /// Composing keeps them (read on their own: `compose_rules::from_preference`).
    /// Made once for each version of the preference (by its SHA-256), so
    /// drafts uploaded one after another don't each normalize every
    /// pattern again.
    pub(crate) fn compose_rules(&self) -> Arc<(Matcher, Vec<String>)> {
        use sha2::Digest as _;
        type Made = Option<([u8; 32], Arc<(Matcher, Vec<String>)>)>;
        static MADE: std::sync::LazyLock<Mutex<Made>> = std::sync::LazyLock::new(Default::default);
        let json = self
            .store
            .preference(crate::manage::composing::PREFERENCE)
            .unwrap_or_default();
        let digest: [u8; 32] = sha2::Sha256::digest(json.as_bytes()).into();
        if let Some((kept, made)) = &*MADE.lock().unwrap_or_else(|e| e.into_inner())
            && *kept == digest
        {
            return made.clone();
        }
        let (rules, domains) = compose_rules::from_preference(&json);
        let made = Arc::new((Matcher::new(&rules), domains));
        *MADE.lock().unwrap_or_else(|e| e.into_inner()) = Some((digest, made.clone()));
        made
    }

    /// Each of `recipients`' keys and certificates (`compose_rules::readiness`),
    /// S/MIME certificates checked against their issuers' revocation lists
    /// (`smime_revocation`): those on this device, and with `fetch` (as a
    /// message goes, never while it is written) those their distribution
    /// points give now.
    pub(crate) fn rules_readiness(
        &self,
        recipients: &[String],
        fetch: bool,
    ) -> compose_rules::Readiness {
        let mut ready = compose_rules::readiness(&self.keyring(), &self.certificates(), recipients);
        let usable = ready.smime_usable();
        if !usable.is_empty() {
            let fetcher = (fetch && !cfg!(test))
                .then(crate::manage::smime::revocation::HttpFetcher::new)
                .and_then(Result::ok);
            let fetcher = fetcher
                .as_ref()
                .map(|f| f as &dyn crate::manage::smime::revocation::RevocationFetcher);
            let found = self.smime_revocation(&usable, fetcher);
            ready.apply_revocation(&found);
        }
        ready
    }

    /// The OpenPGP keys kept for `emails` (any of them, usable or not)
    /// asked for again where their owners publish them (WKD, DNS,
    /// keys.openpgp.org) and merged with what is kept: a revocation or a
    /// new expiry date (a renewal) the owner published since counts before
    /// mail goes to them. At most once every `REFRESH_EVERY` for each
    /// address; lookups that fail change nothing.
    pub(crate) fn refresh_keys(&self, emails: &[String]) {
        /// How long a key asked for again isn't asked for again.
        const REFRESH_EVERY: i64 = 6 * 3600;
        /// The most addresses remembered as asked.
        const REMEMBERED: usize = 1024;
        static ASKED: std::sync::LazyLock<Mutex<HashMap<String, i64>>> =
            std::sync::LazyLock::new(Default::default);
        if cfg!(test) || emails.is_empty() {
            return;
        }
        let now = chrono::Utc::now().timestamp();
        let ring = self.keyring();
        let due: Vec<String> = {
            let mut asked = ASKED.lock().unwrap_or_else(|e| e.into_inner());
            if asked.len() > REMEMBERED {
                asked.retain(|_, at| now - *at < REFRESH_EVERY);
                if asked.len() > REMEMBERED {
                    asked.clear();
                }
            }
            let due: Vec<String> = emails
                .iter()
                .map(|e| e.trim().to_lowercase())
                .filter(|e| ring.has_public_for(e))
                .filter(|e| asked.get(e).is_none_or(|at| now - *at >= REFRESH_EVERY))
                .collect();
            for e in &due {
                asked.insert(e.clone(), now);
            }
            due
        };
        if due.is_empty() {
            return;
        }
        let mut next = crate::manage::openpgp::Keyring::clone(&ring);
        let mut changed = false;
        for email in &due {
            let Ok(tls) = self.tls_connector() else { break };
            if let Ok(Some((data, _))) = crate::sync::keys::lookup(email, tls) {
                changed |= next.refresh_from(&data);
            }
        }
        if changed {
            let _ = self.set_keyring(next);
        }
    }

    /// `d`, about to be sent from `a`, as the rules' encryption has it:
    /// where a rule requires it, encrypted with the kind every such rule
    /// allows (for OpenPGP, keys not here are looked up first, and those
    /// here asked for again), or an error saying why it can't be (no key or
    /// certificate, an expired or revoked one, two kinds required at once),
    /// and nothing is sent. Rules that don't require it change nothing
    /// here: the composer applies the rest. Borrowed when nothing changes.
    pub(crate) fn enforce_rules<'d>(
        &self,
        a: &Account,
        d: &'d Draft,
    ) -> Result<std::borrow::Cow<'d, Draft>> {
        use std::borrow::Cow;
        crate::manage::security_label::check_carried(a, d)?;
        let from = crate::sync::smtp::mailbox_address(a, d).unwrap_or_else(|_| a.email.clone());
        let mut recipients = Vec::new();
        for list in [&d.to, &d.cc, &d.bcc] {
            recipients.extend(
                crate::sync::smtp::recipients(list)?
                    .into_iter()
                    .map(|(_, email)| email),
            );
        }
        let Some(method) = self.rules_method(a, &from, &recipients, d.smime)? else {
            return Ok(Cow::Borrowed(d));
        };
        let smime = method == Method::Smime;
        let inline = d.pgp_inline && !smime;
        if d.encrypt && d.smime == smime && d.pgp_inline == inline {
            return Ok(Cow::Borrowed(d));
        }
        let mut d = d.clone();
        d.encrypt = true;
        d.smime = smime;
        d.pgp_inline = inline;
        Ok(Cow::Owned(d))
    }

    /// The kind of encryption the rules require of `d` (from `a`), if they
    /// require it, without looking anything up or checking keys: for its
    /// copy in the server's Drafts folder, sealed then (or kept on this
    /// device) like a draft to be encrypted. A field still being written
    /// is read as far as it can be (`compose_rules::lenient_addresses`).
    pub(crate) fn rules_require_encryption(&self, a: &Account, d: &Draft) -> Option<Method> {
        let made = self.compose_rules();
        let (matcher, internal) = (&made.0, &made.1);
        if matcher.rules().is_empty() {
            return None;
        }
        let from = crate::sync::smtp::mailbox_address(a, d).unwrap_or_else(|_| a.email.clone());
        let recipients: Vec<String> = [&d.to, &d.cc, &d.bcc]
            .into_iter()
            .flat_map(|list| compose_rules::lenient_addresses(list))
            .collect();
        let sender = Sender {
            account: &a.id,
            from: &from,
            internal_domains: internal,
        };
        let e = matcher.resolve(&sender, &recipients).encryption;
        e.required().then_some(e.method)
    }

    /// The kind of encryption the rules require of mail from `a` (as
    /// `from`) to `recipients`, once every recipient can be encrypted to
    /// that way (`smime_now`: S/MIME is preferred where either is
    /// allowed); `None` when no rule requires it; an error saying why it
    /// can't go. Keys not here are looked up and those here asked for
    /// again, and S/MIME certificates' revocation lists fetched, first.
    fn rules_method(
        &self,
        a: &Account,
        from: &str,
        recipients: &[String],
        smime_now: bool,
    ) -> Result<Option<Method>> {
        let made = self.compose_rules();
        let (matcher, internal) = (&made.0, &made.1);
        if matcher.rules().is_empty() {
            return Ok(None);
        }
        let from = if from.trim().is_empty() {
            a.email.as_str()
        } else {
            from
        };
        let sender = Sender {
            account: &a.id,
            from,
            internal_domains: internal,
        };
        let outcome = matcher.resolve(&sender, recipients);
        let e = &outcome.encryption;
        if !e.required() {
            return Ok(None);
        }
        if let Some(why) = e.conflict.as_ref().and_then(|_| {
            compose_rules::blocked(e, &compose_rules::Readiness::default(), Method::Any)
        }) {
            bail!(why);
        }
        // OpenPGP as it would go: the keys kept asked for again (a
        // revocation, a renewal), those not here looked up.
        if e.method != Method::Smime && self.keyring().has_own() {
            self.refresh_keys(recipients);
        }
        let mut ready = self.rules_readiness(recipients, true);
        ready.require_revocation_checks(e.check_revocation);
        let openpgp_first = e.method == Method::OpenPgp
            || (e.method == Method::Any && !smime_now && ready.own_openpgp);
        if openpgp_first && !ready.ready(Method::OpenPgp) {
            let missing = ready.to_look_up();
            if !missing.is_empty() && !self.find_keys(&missing).is_empty() {
                ready = self.rules_readiness(recipients, false);
                ready.require_revocation_checks(e.check_revocation);
                // `rules_readiness` without fetching: lists fetched just
                // before are kept, and read from there.
            }
        }
        let method = ready.choose(e.method, smime_now);
        if let Some(why) = compose_rules::blocked(e, &ready, method) {
            bail!(why);
        }
        Ok(Some(method))
    }

    /// `raw`, a finished message sent as it is from `a` (as `from`, empty
    /// for the account's own address) to `recipients` (an invitation or
    /// its answer, a read receipt), encrypted to them where a rule requires
    /// it, with the kind it allows (`rules_method`); an error, and nothing
    /// sent, where it can't be. As it is when no rule requires it or it is
    /// encrypted already.
    pub(crate) fn protect_raw_for_rules<'r>(
        &self,
        a: &Account,
        from: &str,
        recipients: &[String],
        raw: &'r [u8],
    ) -> Result<std::borrow::Cow<'r, [u8]>> {
        use std::borrow::Cow;
        if encrypted_already(raw) {
            return Ok(Cow::Borrowed(raw));
        }
        let Some(method) = self.rules_method(a, from, recipients, false)? else {
            return Ok(Cow::Borrowed(raw));
        };
        let from = if from.trim().is_empty() {
            a.email.as_str()
        } else {
            from
        };
        let raw = crate::manage::backend::archive::crlf(raw);
        let protected = if method == Method::Smime {
            crate::manage::smime::protect_with(
                &self.certificates(),
                &raw,
                from,
                recipients,
                false,
                true,
            )?
        } else {
            crate::manage::openpgp::protect(
                &raw,
                from,
                recipients,
                crate::manage::openpgp::Protect {
                    encrypt: true,
                    ..Default::default()
                },
                &self.keyring(),
            )?
        };
        Ok(Cow::Owned(protected))
    }

    /// For mail from `a` (as `from`) sent to each of `recipients` on their
    /// own (an invitation to several guests), checked before any of it
    /// goes: an error saying why when a rule requires encrypting to one of
    /// them and they can't be encrypted to.
    pub(crate) fn check_rules_sendable(
        &self,
        a: &Account,
        from: &str,
        recipients: &[String],
    ) -> Result<()> {
        if !self.rules_require_encryption_to(a, from, recipients) {
            return Ok(());
        }
        for recipient in recipients {
            self.rules_method(a, from, std::slice::from_ref(recipient), false)?;
        }
        Ok(())
    }

    /// Whether a rule requires encrypting mail from `a` (as `from`) to any
    /// of `recipients`: a redirect, which can only go as it came, goes as
    /// an (encrypted) attachment instead.
    pub(crate) fn rules_require_encryption_to(
        &self,
        a: &Account,
        from: &str,
        recipients: &[String],
    ) -> bool {
        let made = self.compose_rules();
        let (matcher, internal) = (&made.0, &made.1);
        if matcher.rules().is_empty() {
            return false;
        }
        let from = if from.trim().is_empty() {
            a.email.as_str()
        } else {
            from
        };
        let sender = Sender {
            account: &a.id,
            from,
            internal_domains: internal,
        };
        matcher.resolve(&sender, recipients).encryption.required()
    }
}

/// Whether `raw` is an encrypted message as a whole: PGP/MIME, inline
/// PGP, or S/MIME enveloped data (not a signature only).
pub(crate) fn encrypted_already(raw: &[u8]) -> bool {
    use crate::manage::crypto;
    // Inline PGP counts only where nothing else goes beside it: an HTML
    // version or a file not encrypted would go in the clear.
    if crypto::encrypted_part(raw).is_some() || crypto::inline_pgp_whole(raw) {
        return true;
    }
    let Ok((headers, _)) = mailparse::parse_headers(raw) else {
        return false;
    };
    use mailparse::MailHeaderMap as _;
    let Some(kind) = headers.get_first_value("Content-Type") else {
        return false;
    };
    let ctype = mailparse::parse_content_type(&kind);
    let mime = ctype.mimetype.to_ascii_lowercase();
    if mime == "application/pkcs7-mime" || mime == "application/x-pkcs7-mime" {
        // RFC 8551 §3.2.2: enveloped (or authenticated enveloped) data,
        // not signed data (a signature in the same type) or certificates.
        let smime_type = ctype
            .params
            .get("smime-type")
            .map(|t| t.to_ascii_lowercase())
            .unwrap_or_default();
        return matches!(smime_type.as_str(), "enveloped-data" | "authenveloped-data");
    }
    false
}

#[cfg(test)]
mod tests {
    use super::encrypted_already;

    #[test]
    fn only_encrypted_messages_count_as_encrypted() {
        let pgp = b"From: a@x\r\nContent-Type: multipart/encrypted; protocol=\"application/pgp-encrypted\"; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: application/pgp-encrypted\r\n\r\nVersion: 1\r\n\r\n--b\r\nContent-Type: application/octet-stream\r\n\r\n-----BEGIN PGP MESSAGE-----\r\nabc\r\n-----END PGP MESSAGE-----\r\n--b--\r\n";
        assert!(encrypted_already(pgp));
        let smime = b"From: a@x\r\nContent-Type: application/pkcs7-mime; smime-type=enveloped-data; name=smime.p7m\r\n\r\nMIAG\r\n";
        assert!(encrypted_already(smime));
        let signed = b"From: a@x\r\nContent-Type: application/pkcs7-mime; smime-type=signed-data; name=smime.p7m\r\n\r\nMIAG\r\n";
        assert!(!encrypted_already(signed));
        let inline = b"From: a@x\r\nContent-Type: text/plain\r\n\r\n-----BEGIN PGP MESSAGE-----\r\nabc\r\n-----END PGP MESSAGE-----\r\n";
        assert!(encrypted_already(inline));
        let plain = b"From: a@x\r\nContent-Type: text/plain\r\n\r\nHello -----BEGIN PGP MESSAGE----- in the text\r\n";
        assert!(!encrypted_already(plain));
        // An armored text with a file that isn't encrypted beside it, or
        // an HTML version: the rest would go in the clear.
        let with_file = b"From: a@x\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\n-----BEGIN PGP MESSAGE-----\r\nabc\r\n-----END PGP MESSAGE-----\r\n--b\r\nContent-Type: application/pdf; name=plans.pdf\r\nContent-Disposition: attachment; filename=plans.pdf\r\n\r\n%PDF-1.4\r\n--b--\r\n";
        assert!(!encrypted_already(with_file));
        let with_html = b"From: a@x\r\nContent-Type: multipart/alternative; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\n-----BEGIN PGP MESSAGE-----\r\nabc\r\n-----END PGP MESSAGE-----\r\n--b\r\nContent-Type: text/html\r\n\r\n<p>The plans</p>\r\n--b--\r\n";
        assert!(!encrypted_already(with_html));
        // With its files encrypted too: encrypted.
        let with_pgp = b"From: a@x\r\nContent-Type: multipart/mixed; boundary=b\r\n\r\n--b\r\nContent-Type: text/plain\r\n\r\n-----BEGIN PGP MESSAGE-----\r\nabc\r\n-----END PGP MESSAGE-----\r\n--b\r\nContent-Type: application/octet-stream; name=plans.pdf.pgp\r\nContent-Disposition: attachment; filename=plans.pdf.pgp\r\nContent-Transfer-Encoding: base64\r\n\r\nwcBMAw==\r\n--b--\r\n";
        assert!(encrypted_already(with_pgp));
        // A signature quoting an armored message isn't encryption.
        let p7s = b"From: a@x\r\nContent-Type: application/pkcs7-signature; name=smime.p7s\r\n\r\n-----BEGIN PGP MESSAGE-----\r\nabc\r\n-----END PGP MESSAGE-----\r\n";
        assert!(!encrypted_already(p7s));
    }
}
