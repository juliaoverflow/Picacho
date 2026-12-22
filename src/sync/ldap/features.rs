//! What a server says it can do: its root DSE (RFC 4512 §5.1), read once
//! signed in, since a server may offer more to someone it knows.
use super::*;

/// The most values kept of each root DSE attribute. Servers list some 40
/// controls and extensions.
const MAX_FEATURES: usize = 256;

/// Active Directory's `supportedCapabilities` (MS-ADTS §3.1.1.3.4.3): a
/// domain controller, and its lightweight directory service.
const ACTIVE_DIRECTORY: &[&str] = &["1.2.840.113556.1.4.800", "1.2.840.113556.1.4.1851"];

/// What the root DSE says, of what Picacho uses.
#[derive(Debug, Default)]
pub(super) struct Features {
    /// The base DN for searching: Active Directory's default naming
    /// context, or the first of the server's naming contexts.
    pub base: Option<String>,
    /// Content synchronization (`sync`).
    pub sync: bool,
    /// Who am I? (`whoami`).
    pub who_am_i: bool,
    /// Password Modify (`password`).
    pub changes_passwords: bool,
}

impl Session {
    pub(super) fn features(&mut self) -> Result<Features> {
        let filter = filter::encode("(objectClass=*)")?;
        let (entries, _) = self.search(&Query {
            base: "",
            scope: Scope::Base,
            filter: &filter,
            attributes: &[
                "defaultNamingContext",
                "namingContexts",
                "supportedControl",
                "supportedExtension",
                "supportedCapabilities",
            ],
            limit: 1,
            page: 0,
            seconds: TIME_LIMIT,
            values: MAX_FEATURES,
        })?;
        let Some(root) = entries.first() else {
            return Ok(Features::default());
        };
        let lists = |attribute: &str, oid: &str| root.texts(attribute).any(|v| v == oid);
        sort::learn(
            &self.address,
            root.texts("supportedControl").next().is_some(),
            lists("supportedControl", sort::REQUEST),
            ACTIVE_DIRECTORY
                .iter()
                .any(|oid| lists("supportedCapabilities", oid)),
        );
        Ok(Features {
            base: root
                .text("defaultNamingContext")
                .or_else(|| root.text("namingContexts")),
            sync: lists("supportedControl", sync::REQUEST),
            who_am_i: lists("supportedExtension", whoami::WHO_AM_I),
            changes_passwords: lists("supportedExtension", password::PASSWORD_MODIFY),
        })
    }
}
