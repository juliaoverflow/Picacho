//! Recipient rules' encryption, enforced as mail is sent
//! (`compose_rules`): whatever made the draft, a message to someone a rule
//! requires encrypting goes encrypted, with the kind it names, or not at
//! all; mail Picacho sends as it is (invitations, redirects, read
//! receipts) isn't sent them in the clear. The composer says all this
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
    /// S/MIME certificates a revocation list on this device revokes marked
    /// so (`smime_revoked`: nothing is fetched).
    pub(crate) fn rules_readiness(&self, recipients: &[String]) -> compose_rules::Readiness {
        let mut ready = compose_rules::readiness(&self.keyring(), &self.certificates(), recipients);
        let revoked = self.smime_revoked(&ready.smime_usable());
        ready.revoke_smime(&revoked);
        ready
    }

    /// `d`, about to be sent from `a`, as the rules' encryption has it:
    /// where a rule requires it, encrypted with the kind every such rule
    /// allows (for OpenPGP, keys not here are looked up first), or an
    /// error saying why it can't be (no key or certificate, an expired or
    /// revoked one, two kinds required at once), and nothing is sent.
    /// Rules that don't require it change nothing here: the composer
    /// applies the rest. Borrowed when nothing changes.
    pub(crate) fn enforce_rules<'d>(
        &self,
        a: &Account,
        d: &'d Draft,
    ) -> Result<std::borrow::Cow<'d, Draft>> {
        use std::borrow::Cow;
        let Some(smime) = self.required_encryption(a, d)? else {
            return Ok(Cow::Borrowed(d));
        };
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

    /// Whether the rules require `d` (from `a`) encrypted: `Some(true)`
    /// with S/MIME, `Some(false)` with OpenPGP, once every recipient can
    /// be encrypted to that way; an error when none can be.
    fn required_encryption(&self, a: &Account, d: &Draft) -> Result<Option<bool>> {
        let made = self.compose_rules();
        let (matcher, internal) = (&made.0, &made.1);
        if matcher.rules().is_empty() {
            return Ok(None);
        }
        let from = crate::sync::smtp::mailbox_address(a, d).unwrap_or_else(|_| a.email.clone());
        let mut recipients = Vec::new();
        for list in [&d.to, &d.cc, &d.bcc] {
            recipients.extend(
                crate::sync::smtp::recipients(list)?
                    .into_iter()
                    .map(|(_, email)| email),
            );
        }
        let sender = Sender {
            account: &a.id,
            from: &from,
            internal_domains: internal,
        };
        let outcome = matcher.resolve(&sender, &recipients);
        let e = &outcome.encryption;
        if !e.required() {
            return Ok(None);
        }
        let mut ready = self.rules_readiness(&recipients);
        if let Some(why) = e
            .conflict
            .as_ref()
            .and_then(|_| compose_rules::blocked(e, &ready, Method::Any))
        {
            bail!(why);
        }
        // OpenPGP as it would go: look up the keys not here (or no longer
        // usable: a renewed key may be published) before deciding.
        let openpgp_first = e.method == Method::OpenPgp
            || (e.method == Method::Any && !d.smime && ready.own_openpgp);
        if openpgp_first && !ready.ready(Method::OpenPgp) {
            let missing = ready.to_look_up();
            if !missing.is_empty() && !self.find_keys(&missing).is_empty() {
                ready = self.rules_readiness(&recipients);
            }
        }
        let method = ready.choose(e.method, d.smime);
        if let Some(why) = compose_rules::blocked(e, &ready, method) {
            bail!(why);
        }
        Ok(Some(method == Method::Smime))
    }

    /// An error when mail sent as it is from `a` (as `from`) to
    /// `recipients` would reach, unencrypted, someone a rule requires
    /// encrypting mail to. `raw` is what is sent, when it may itself be
    /// encrypted already (a redirected message): that goes.
    pub(crate) fn refuse_cleartext(
        &self,
        a: &Account,
        from: &str,
        recipients: &[String],
        raw: Option<&[u8]>,
    ) -> Result<()> {
        if raw.is_some_and(encrypted_already) {
            return Ok(());
        }
        let made = self.compose_rules();
        let (matcher, internal) = (&made.0, &made.1);
        if matcher.rules().is_empty() {
            return Ok(());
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
        match compose_rules::refuses_cleartext(matcher, &sender, recipients) {
            Some(why) => bail!(why),
            None => Ok(()),
        }
    }
}

/// Whether `raw` is an encrypted message as a whole: PGP/MIME, inline
/// PGP, or S/MIME enveloped data (not a signature only).
fn encrypted_already(raw: &[u8]) -> bool {
    use crate::manage::crypto;
    if crypto::encrypted_part(raw).is_some() || crypto::inline_pgp_in_parts(raw) {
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
    // Inline PGP in a single part.
    let text = crate::manage::crypto::sender_encrypted(raw);
    text && memchr::memmem::find(raw, b"-----BEGIN PGP MESSAGE-----").is_some()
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
    }
}
