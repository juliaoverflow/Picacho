//! Changing the signed-in user's password (Password Modify, RFC 3062).
//!
//! Only over TLS, or to this computer (`Security::Plain`, such as an SSH
//! tunnel's end), where the sign-in itself already sent the password. The
//! user is signed in as with the current password first, so the request
//! names no user (`userIdentity`): it is about whoever is signed in.
use super::*;

pub(super) const PASSWORD_MODIFY: &str = "1.3.6.1.4.1.4203.1.11.1";
/// The longest password a server may make up, in octets.
const MAX_GENERATED: usize = 1024;

/// PasswdModifyRequestValue's and PasswdModifyResponseValue's fields.
const OLD_PASSWORD: u8 = 0x81;
const NEW_PASSWORD: u8 = 0x82;
const GENERATED_PASSWORD: u8 = 0x80;

const CONSTRAINT_VIOLATION: i64 = 19;
const UNWILLING_TO_PERFORM: i64 = 53;

/// Changes the password of `login`'s user from the one it holds to `new`.
/// Returns the password the server chose instead, if it did: then that is
/// the user's password now.
pub fn change_password(
    url: &str,
    login: &Login<'_>,
    tls: &crate::sync::trust::Tls,
    new: &str,
) -> Result<Option<Zeroizing<String>>> {
    let door = Door::new(url, login, tls)?;
    let mut session = Session::open_any(&door.targets, tls)?;
    session.sign_in_to_change(login)?;
    // An expired password can leave nothing allowed but changing it (the
    // root DSE included): then the change itself is the question.
    if let Ok(features) = session.features() {
        ensure!(
            features.changes_passwords,
            t!("sync-ldap-the-directory-doesnt-change-passwords")
        );
    }
    let answer = session.modify_password(login.password, new);
    match answer {
        Ok((outcome, generated)) if outcome.code == SUCCESS => {
            session.close();
            Ok(generated)
        }
        Ok((outcome, _)) => Err(refusal(&outcome)),
        // Sent, and no answer came: whether the new one signs in tells.
        Err(_) => {
            let changed = Session::open_any(&door.targets, tls)
                .and_then(|mut s| s.bind(login.user, new).map(|()| s.close()));
            ensure!(
                changed.is_ok(),
                t!("sync-ldap-the-directory-didnt-say-whether-the-password")
            );
            Ok(None)
        }
    }
}

impl Session {
    /// Signs in with the current password, which must be right.
    pub(super) fn sign_in_to_change(&mut self, login: &Login<'_>) -> Result<()> {
        ensure!(
            matches!(self.conn, Conn::Tls(_)) || super::super::proxy::loopback(&self.host),
            t!("sync-ldap-changing-the-password-needs-encryption")
        );
        // A DN with no password would sign in as no one (`bind`), and an
        // anonymous connection has no password (RFC 3062 §1).
        let Some(outcome) = self.simple_bind(login.user, login.password)? else {
            bail!(t!("sync-ldap-sign-in-with-both-a-user-and"));
        };
        match outcome.code {
            SUCCESS => Ok(()),
            INVALID_CREDENTIALS => bail!(t!("sync-ldap-the-current-password-is-wrong")),
            _ => Err(outcome.error("")),
        }
    }

    /// Asks for the change: the server's answer, and the password it made
    /// up, if it did.
    fn modify_password(
        &mut self,
        old: &str,
        new: &str,
    ) -> Result<(Outcome, Option<Zeroizing<String>>)> {
        // Each buffer with its whole room from the start: one that grew
        // would leave the passwords behind in the memory it had.
        let room = old.len() + new.len() + FRAMING;
        let mut fields = Zeroizing::new(Vec::with_capacity(room));
        ber::tlv(&mut fields, OLD_PASSWORD, old.as_bytes());
        ber::tlv(&mut fields, NEW_PASSWORD, new.as_bytes());
        let mut value = Zeroizing::new(Vec::with_capacity(room + FRAMING));
        ber::tlv(&mut value, ber::SEQUENCE, &fields);
        let mut content = Zeroizing::new(Vec::with_capacity(room + 2 * FRAMING));
        ber::tlv(&mut content, REQUEST_NAME, PASSWORD_MODIFY.as_bytes());
        ber::tlv(&mut content, REQUEST_VALUE, &value);
        let mut op = Zeroizing::new(Vec::with_capacity(room + 3 * FRAMING));
        ber::tlv(&mut op, EXTENDED_REQUEST, &content);
        let (outcome, value) = self.extended(&op)?;
        // One that can't be read was changed all the same, to the password
        // asked for: a server makes one up only where none was (§3).
        let generated = value.and_then(|v| generated(&v));
        Ok((outcome, generated))
    }
}

/// The password in a PasswdModifyResponseValue, if there's one to read.
fn generated(value: &[u8]) -> Option<Zeroizing<String>> {
    let fields = ber::Reader::new(value).expect(ber::SEQUENCE).ok()?;
    let password = fields.children().optional(GENERATED_PASSWORD).ok()??.body;
    (1..=MAX_GENERATED)
        .contains(&password.len())
        .then(|| std::str::from_utf8(password).ok())
        .flatten()
        .map(|p| Zeroizing::new(p.to_owned()))
}

/// Why the password wasn't changed, put for people.
fn refusal(outcome: &Outcome) -> anyhow::Error {
    let message = shown(&outcome.message);
    match outcome.code {
        INVALID_CREDENTIALS => anyhow::anyhow!(t!("sync-ldap-the-current-password-is-wrong")),
        // A policy's no: too short, used before, changed too recently.
        CONSTRAINT_VIOLATION | UNWILLING_TO_PERFORM => anyhow::anyhow!(t!(
            "sync-ldap-the-directory-refused-the-new-password",
            said = if message.is_empty() { "nothing" } else { "why" },
            message = message
        )),
        INSUFFICIENT_ACCESS => {
            anyhow::anyhow!(t!("sync-ldap-the-directory-doesnt-let-you-change"))
        }
        CONFIDENTIALITY_REQUIRED | STRONGER_AUTH_REQUIRED => {
            anyhow::anyhow!(t!("sync-ldap-changing-the-password-needs-encryption"))
        }
        _ => outcome.error(""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_passwords_are_read_within_bounds() {
        let value = |tag, password: &[u8]| {
            let mut out = Vec::new();
            ber::constructed(&mut out, ber::SEQUENCE, |s| ber::tlv(s, tag, password));
            out
        };
        let read = |v: &[u8]| generated(v).map(|p| p.to_string());
        assert_eq!(read(&value(0x80, b"s3cret")), Some("s3cret".into()));
        assert_eq!(read(&value(0x80, b"")), None);
        assert_eq!(read(&value(0x80, b"\xff")), None);
        assert_eq!(read(&value(0x80, &[b'a'; MAX_GENERATED + 1])), None);
        assert_eq!(read(&value(0x81, b"other")), None);
        assert_eq!(read(b""), None);
        assert_eq!(read(b"\x30\x05oops"), None);
    }
}
