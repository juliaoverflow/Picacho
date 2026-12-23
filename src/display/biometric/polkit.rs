//! The desktop's own authentication dialog, through polkit, for computers
//! without an enrolled fingerprint: polkit's agent (GNOME Shell's, KDE's,
//! or another desktop's) asks for whatever the account's sign-in accepts
//! (its password, or a fingerprint or smart card where PAM is set up so).
//!
//! It asks for Picacho's own action, `tech.pinal.picacho.unlock`, which a
//! package installs (`packaging/linux/tech.pinal.picacho.policy`, in
//! `/usr/share/polkit-1/actions`): `auth_self` for the active session,
//! never kept, so every unlock authenticates again. Without it (Flatpak
//! can't install one) this isn't offered.
//!
//! The subject is this process's own system-bus connection (polkit's
//! `system-bus-name`), which the bus vouches for, rather than a process id
//! another process could come to hold.
//!
//! An action that would be granted without authenticating (a local rule
//! saying "yes", an authorization kept from before) proves nothing about
//! who is at the computer, so it isn't offered, and isn't accepted.
use super::{Asking, Failure};
use async_io::Timer;
use futures_lite::future::or;
use std::collections::HashMap;
use std::future::Future;
use std::time::Duration;
use zbus::proxy::CacheProperties;
use zbus::zvariant::Value;
use zbus::{Connection, Proxy};

/// The action Picacho's policy file defines.
pub const ACTION: &str = "tech.pinal.picacho.unlock";

const BUS: &str = "org.freedesktop.PolicyKit1";
const PATH: &str = "/org/freedesktop/PolicyKit1/Authority";
const AUTHORITY: &str = "org.freedesktop.PolicyKit1.Authority";
/// CheckAuthorizationFlags: AllowUserInteraction.
const ALLOW_USER_INTERACTION: u32 = 1;
/// Finding polkit and asking it without the dialog.
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);
/// How long the dialog may stay up; polkit's agents time out sooner.
const PROMPT_TIMEOUT: Duration = Duration::from_secs(5 * 60);

/// Whether polkit has Picacho's action and would ask this session to
/// authenticate for it.
pub fn available() -> bool {
    async_io::block_on(within(PROBE_TIMEOUT, async {
        let connection = Connection::system().await?;
        let authority = authority(&connection, BUS).await?;
        check(&connection, &authority, false, "").await
    }))
    .and_then(|r| r.ok())
    .is_some_and(|reply| reply.precheck() == Precheck::Asks)
}

/// Shows the desktop's authentication dialog for Picacho's action, and
/// answers how it ended.
pub fn authenticate(asking: &mut Asking) {
    authenticate_with(asking, Connection::system(), BUS);
}

/// `authenticate`, with polkit at `bus` on the bus `connect` connects to.
fn authenticate_with(
    asking: &mut Asking,
    connect: impl Future<Output = zbus::Result<Connection>>,
    bus: &str,
) {
    let cancelled = asking.cancelled();
    let answer = async_io::block_on(async {
        let ready = within(PROBE_TIMEOUT, async {
            let connection = connect.await?;
            let authority = authority(&connection, bus).await?;
            let reply = check(&connection, &authority, false, "").await?;
            Ok::<_, zbus::Error>((connection, authority, reply))
        })
        .await;
        let (connection, authority) = match ready {
            Some(Ok((c, a, reply))) => match reply.precheck() {
                Precheck::Asks => (c, a),
                Precheck::Grants => {
                    return Err(Failure::Failed(t!("biometric-polkit-grants").into()));
                }
                Precheck::Denies => {
                    return Err(Failure::Failed(t!("biometric-polkit-denies").into()));
                }
            },
            Some(Err(e)) => return Err(unusable(&e)),
            None => return Err(Failure::Failed(t!("biometric-polkit-not-answering").into())),
        };
        // Names this request, so it can be taken back.
        let id = format!("picacho-unlock-{}", uuid::Uuid::new_v4().simple());
        let asked = or(
            or(
                async { Some(check(&connection, &authority, true, &id).await) },
                async {
                    cancelled.await;
                    None
                },
            ),
            async {
                Timer::after(PROMPT_TIMEOUT).await;
                None
            },
        )
        .await;
        match asked {
            Some(Ok(reply)) => reply.outcome(),
            Some(Err(e)) => match &e {
                // Taken away (another request, the agent quitting).
                zbus::Error::MethodError(name, _, _)
                    if name.as_str() == "org.freedesktop.PolicyKit1.Error.Cancelled" =>
                {
                    Err(Failure::Cancelled)
                }
                _ => Err(unusable(&e)),
            },
            None => {
                // The dialog goes away with the request.
                let _ = within(
                    PROBE_TIMEOUT,
                    authority.call_method("CancelCheckAuthorization", &(id.as_str(),)),
                )
                .await;
                Err(Failure::Cancelled)
            }
        }
    });
    asking.answer(answer);
}

async fn authority(connection: &Connection, bus: &str) -> zbus::Result<Proxy<'static>> {
    zbus::proxy::Builder::new(connection)
        .destination(bus.to_owned())?
        .path(PATH)?
        .interface(AUTHORITY)?
        .cache_properties(CacheProperties::No)
        .build()
        .await
}

/// polkit's AuthorizationResult.
#[derive(Debug, serde::Deserialize, zbus::zvariant::Type)]
#[cfg_attr(test, derive(Clone, serde::Serialize))]
struct Reply {
    authorized: bool,
    challenge: bool,
    details: HashMap<String, String>,
}

/// What asking without the dialog says.
#[derive(Debug, PartialEq, Eq)]
enum Precheck {
    /// It would authenticate: offered.
    Asks,
    /// It would be allowed without authenticating: proves nothing.
    Grants,
    /// Not for this session (inactive, remote) or this account.
    Denies,
}

impl Reply {
    fn precheck(&self) -> Precheck {
        match (self.authorized, self.challenge) {
            (true, _) => Precheck::Grants,
            (false, true) => Precheck::Asks,
            (false, false) => Precheck::Denies,
        }
    }
    /// How the dialog ended.
    fn outcome(&self) -> super::Answer {
        if self.authorized {
            Ok(())
        } else if self.details.contains_key("polkit.dismissed") {
            Err(Failure::Cancelled)
        } else {
            Err(Failure::Failed(t!("biometric-polkit-denies").into()))
        }
    }
}

/// polkit's CheckAuthorization for `ACTION`, about this connection.
async fn check(
    connection: &Connection,
    authority: &Proxy<'_>,
    interactive: bool,
    cancellation_id: &str,
) -> zbus::Result<Reply> {
    let name = connection
        .unique_name()
        .ok_or_else(|| zbus::Error::Failure("no name on the system bus".into()))?
        .to_string();
    let subject: (&str, HashMap<&str, Value<'_>>) = (
        "system-bus-name",
        HashMap::from([("name", Value::from(name.as_str()))]),
    );
    let details: HashMap<&str, &str> = HashMap::new();
    let flags = if interactive {
        ALLOW_USER_INTERACTION
    } else {
        0
    };
    authority
        .call(
            "CheckAuthorization",
            &(subject, ACTION, details, flags, cancellation_id),
        )
        .await
}

/// `future`'s output, or `None` once `limit` passes.
async fn within<T>(limit: Duration, future: impl Future<Output = T>) -> Option<T> {
    or(async { Some(future.await) }, async {
        Timer::after(limit).await;
        None
    })
    .await
}

/// polkit couldn't be asked; the details go to the log, not the screen.
fn unusable(e: &zbus::Error) -> Failure {
    eprintln!("Picacho: polkit: {e}");
    Failure::Failed(t!("biometric-polkit-couldnt-be-used").into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn reply(authorized: bool, challenge: bool, details: &[(&str, &str)]) -> Reply {
        Reply {
            authorized,
            challenge,
            details: details
                .iter()
                .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
                .collect(),
        }
    }

    #[test]
    fn only_an_action_that_authenticates_is_offered() {
        assert_eq!(reply(false, true, &[]).precheck(), Precheck::Asks);
        assert_eq!(reply(true, false, &[]).precheck(), Precheck::Grants);
        assert_eq!(reply(true, true, &[]).precheck(), Precheck::Grants);
        assert_eq!(reply(false, false, &[]).precheck(), Precheck::Denies);
    }

    #[test]
    fn the_dialog_ends_three_ways() {
        assert_eq!(reply(true, false, &[]).outcome(), Ok(()));
        assert_eq!(
            reply(false, false, &[("polkit.dismissed", "true")]).outcome(),
            Err(Failure::Cancelled)
        );
        assert!(matches!(
            reply(false, true, &[]).outcome(),
            Err(Failure::Failed(_))
        ));
    }

    #[test]
    fn the_reply_reads_as_polkits_struct() {
        use zbus::zvariant::Type;
        assert_eq!(Reply::SIGNATURE.to_string(), "(bba{ss})");
    }

    mod mock {
        use super::super::*;
        use std::sync::{Arc, Mutex};
        use zbus::message::Header;
        use zbus::zvariant::OwnedValue;

        /// One CheckAuthorization as the mock saw it.
        #[derive(Debug, Clone)]
        pub struct Asked {
            pub subject_kind: String,
            pub subject_name: Option<String>,
            pub sender: Option<String>,
            pub action: String,
            pub flags: u32,
            pub id: String,
        }

        #[derive(Default)]
        pub struct Seen {
            pub asked: Vec<Asked>,
            pub cancelled: Vec<String>,
        }

        pub struct Authority {
            pub precheck: Reply,
            /// `None`: the dialog stays up until the request is cancelled.
            pub dialog: Option<Reply>,
            pub seen: Arc<Mutex<Seen>>,
            pub cancel: Arc<std::sync::atomic::AtomicBool>,
        }

        #[zbus::interface(name = "org.freedesktop.PolicyKit1.Authority")]
        impl Authority {
            async fn check_authorization(
                &self,
                subject: (String, HashMap<String, OwnedValue>),
                action_id: String,
                _details: HashMap<String, String>,
                flags: u32,
                cancellation_id: String,
                #[zbus(header)] header: Header<'_>,
            ) -> zbus::fdo::Result<Reply> {
                let subject_name = subject
                    .1
                    .get("name")
                    .and_then(|v| String::try_from(v.clone()).ok());
                self.seen.lock().unwrap().asked.push(Asked {
                    subject_kind: subject.0,
                    subject_name,
                    sender: header.sender().map(|s| s.to_string()),
                    action: action_id,
                    flags,
                    id: cancellation_id,
                });
                if flags & ALLOW_USER_INTERACTION == 0 {
                    return Ok(self.precheck.clone());
                }
                match &self.dialog {
                    Some(reply) => Ok(reply.clone()),
                    None => {
                        while !self.cancel.load(std::sync::atomic::Ordering::SeqCst) {
                            Timer::after(Duration::from_millis(20)).await;
                        }
                        Err(zbus::fdo::Error::Failed("cancelled".into()))
                    }
                }
            }
            fn cancel_check_authorization(&self, id: String) {
                self.seen.lock().unwrap().cancelled.push(id);
                self.cancel.store(true, std::sync::atomic::Ordering::SeqCst);
            }
        }
    }

    use super::super::testbus::PrivateBus;
    use std::sync::{Arc, Mutex};

    const NAME: &str = "tech.pinal.picacho.test.PolicyKit1";

    fn serve(
        bus: &PrivateBus,
        precheck: Reply,
        dialog: Option<Reply>,
    ) -> (zbus::Connection, Arc<Mutex<mock::Seen>>) {
        let seen = Arc::new(Mutex::new(mock::Seen::default()));
        let authority = mock::Authority {
            precheck,
            dialog,
            seen: seen.clone(),
            cancel: Arc::default(),
        };
        let connection = async_io::block_on(async {
            zbus::connection::Builder::address(bus.address.as_str())?
                .name(NAME)?
                .serve_at(PATH, authority)?
                .build()
                .await
        })
        .unwrap();
        (connection, seen)
    }

    #[test]
    fn the_dialog_confirms_the_person_about_this_connection() {
        let Some(bus) = PrivateBus::start() else {
            return;
        };
        let (_polkit, seen) = serve(&bus, reply(false, true, &[]), Some(reply(true, false, &[])));
        let (mut asking, mut answer, _status, _cancel) = super::super::test_asking();
        authenticate_with(&mut asking, bus.connect(), NAME);
        assert_eq!(answer.try_recv(), Ok(Some(Ok(()))));
        let asked = seen.lock().unwrap().asked.clone();
        assert_eq!(asked.len(), 2, "{asked:?}");
        for a in &asked {
            assert_eq!(a.action, ACTION);
            assert_eq!(a.subject_kind, "system-bus-name");
            // The bus vouches for the sender: the subject is it.
            assert!(a.sender.is_some());
            assert_eq!(a.subject_name, a.sender);
        }
        assert_eq!(
            (asked[0].flags, asked[1].flags),
            (0, ALLOW_USER_INTERACTION)
        );
        assert!(asked[1].id.starts_with("picacho-unlock-"));
    }

    #[test]
    fn an_action_granted_without_signing_in_is_refused() {
        let Some(bus) = PrivateBus::start() else {
            return;
        };
        let (_polkit, seen) = serve(&bus, reply(true, false, &[]), Some(reply(true, false, &[])));
        let (mut asking, mut answer, _status, _cancel) = super::super::test_asking();
        authenticate_with(&mut asking, bus.connect(), NAME);
        assert_eq!(
            answer.try_recv(),
            Ok(Some(Err(Failure::Failed(
                t!("biometric-polkit-grants").into()
            ))))
        );
        assert_eq!(seen.lock().unwrap().asked.len(), 1, "no dialog asked for");
    }

    #[test]
    fn dismissing_the_dialog_is_cancelling() {
        let Some(bus) = PrivateBus::start() else {
            return;
        };
        let (_polkit, _seen) = serve(
            &bus,
            reply(false, true, &[]),
            Some(reply(false, false, &[("polkit.dismissed", "true")])),
        );
        let (mut asking, mut answer, _status, _cancel) = super::super::test_asking();
        authenticate_with(&mut asking, bus.connect(), NAME);
        assert_eq!(answer.try_recv(), Ok(Some(Err(Failure::Cancelled))));
    }

    #[test]
    fn cancelling_takes_the_dialog_away() {
        let Some(bus) = PrivateBus::start() else {
            return;
        };
        let (_polkit, seen) = serve(&bus, reply(false, true, &[]), None);
        let (mut asking, mut answer, _status, cancel) = super::super::test_asking();
        let cancelling = crate::sys::thread::spawn(move || {
            crate::sys::thread::sleep(Duration::from_millis(200));
            drop(cancel);
        });
        let started = web_time::Instant::now();
        authenticate_with(&mut asking, bus.connect(), NAME);
        cancelling.join().unwrap();
        assert_eq!(answer.try_recv(), Ok(Some(Err(Failure::Cancelled))));
        assert!(started.elapsed() < Duration::from_secs(3));
        let seen = seen.lock().unwrap();
        assert_eq!(seen.cancelled.len(), 1);
        assert_eq!(seen.cancelled[0], seen.asked[1].id, "the same request");
    }

    /// Against this computer's polkit: an action that isn't registered is
    /// never offered, and asking never hangs. `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn asks_the_system_bus() {
        let started = web_time::Instant::now();
        let offered = available();
        assert!(started.elapsed() < PROBE_TIMEOUT + Duration::from_secs(1));
        eprintln!("polkit action {ACTION} offered: {offered}");
        // A real, registered action, to check the reply's shape.
        let reply = async_io::block_on(async {
            let connection = Connection::system().await?;
            let authority = authority(&connection, BUS).await?;
            let name = connection.unique_name().unwrap().to_string();
            let subject: (&str, HashMap<&str, Value<'_>>) = (
                "system-bus-name",
                HashMap::from([("name", Value::from(name.as_str()))]),
            );
            authority
                .call::<_, _, Reply>(
                    "CheckAuthorization",
                    &(
                        subject,
                        "org.freedesktop.login1.reboot",
                        HashMap::<&str, &str>::new(),
                        0u32,
                        "",
                    ),
                )
                .await
        });
        eprintln!("login1.reboot: {reply:?}");
        assert!(reply.is_ok(), "{reply:?}");
    }
}
