//! Retry classification for read-only synchronization. Authentication failures,
//! invalid responses and rejected commands require an explicit later refresh.
use crate::sync::imap_session::ImapError;
pub(crate) fn transient(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| {
        if let Some(error) = cause.downcast_ref::<std::io::Error>() {
            return matches!(
                error.kind(),
                std::io::ErrorKind::TimedOut
                    | std::io::ErrorKind::WouldBlock
                    | std::io::ErrorKind::ConnectionReset
                    | std::io::ErrorKind::ConnectionAborted
                    | std::io::ErrorKind::BrokenPipe
                    | std::io::ErrorKind::UnexpectedEof
            );
        }
        matches!(
            cause.downcast_ref::<ImapError>(),
            Some(ImapError::ConnectionLost)
        )
    })
}

/// A server that couldn't be reached at all: its name didn't resolve or no
/// connection could be made. Nothing was sent; trying later may work.
#[derive(Debug)]
pub(crate) struct Unreachable(pub(crate) String);
impl std::fmt::Display for Unreachable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for Unreachable {}

/// Whether trying again later may work: a lost connection, or a server
/// that couldn't be reached (refused, no route, no network, a name that
/// didn't resolve, an HTTP request that couldn't connect or timed out), or
/// one that asked to be asked later (a busy DAV server).
pub(crate) fn later(error: &anyhow::Error) -> bool {
    transient(error)
        || error.chain().any(|cause| {
            if cause.is::<Unreachable>() || cause.is::<super::dav::Busy>() {
                return true;
            }
            if let Some(e) = cause.downcast_ref::<reqwest::Error>() {
                return e.is_connect() || e.is_timeout();
            }
            cause.downcast_ref::<std::io::Error>().is_some_and(|e| {
                matches!(
                    e.kind(),
                    std::io::ErrorKind::ConnectionRefused
                        | std::io::ErrorKind::NotConnected
                        | std::io::ErrorKind::AddrNotAvailable
                        | std::io::ErrorKind::NetworkUnreachable
                        | std::io::ErrorKind::HostUnreachable
                        | std::io::ErrorKind::NetworkDown
                )
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreachable_servers_are_tried_later() {
        for kind in [
            std::io::ErrorKind::TimedOut,
            std::io::ErrorKind::ConnectionRefused,
            std::io::ErrorKind::NetworkUnreachable,
            std::io::ErrorKind::HostUnreachable,
        ] {
            let e = anyhow::Error::new(std::io::Error::from(kind)).context("while saving");
            assert!(later(&e), "{kind:?}");
        }
        assert!(later(&anyhow::Error::new(Unreachable("no route".into()))));
        assert!(later(&anyhow::Error::new(super::super::dav::Busy {
            seconds: 5
        })));
        // A refusal is final: asking again changes nothing.
        assert!(!later(&anyhow::anyhow!("the server refused")));
        assert!(!later(&anyhow::Error::new(std::io::Error::from(
            std::io::ErrorKind::PermissionDenied
        ))));
    }
}
