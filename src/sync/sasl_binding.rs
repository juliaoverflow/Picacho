//! The TLS channel bindings a sign-in may be bound to (RFC 5929's
//! `tls-server-end-point`, RFC 9266's `tls-exporter`), and which one a
//! server is given.
//!
//! Mail protocols list the -PLUS mechanisms but not the bindings a server
//! takes, and one that knows only the other refuses the sign-in (RFC 5802
//! §7's `unsupported-channel-binding-type`, or a plain NO). So a server not
//! signed in to before is given `tls-exporter`, TLS 1.3's default (RFC 9266
//! §3), and where that sign-in fails, `tls-server-end-point` on a connection
//! of its own (`signing_in`). What worked is remembered, so a wrong password
//! is tried twice only until then.
//!
//! Neither attempt is ever an unbound one: a machine in the middle can't
//! have the binding dropped by refusing it. Nor by hiding the -PLUS
//! mechanisms, once a server has taken one: the unbound SCRAM or GS2 left
//! then says the client has a binding (`y`, RFC 5802 §6), which a server
//! that offered -PLUS must refuse. Elsewhere it says `n`: servers behind a
//! TLS-ending proxy offer no -PLUS, and some would refuse `y`.
//!
//! A password that PRECIS and SASLprep prepare differently (`sync::precis`)
//! is tried the same way: as OpaqueString first, and as SASLprep where the
//! server refuses that. With both unknown, a sign-in is tried three times at
//! most; a password with one form costs no attempt more than before.
use crate::sync::precis::Form;
use anyhow::Result;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::Duration;
use web_time::Instant;

/// How long what a server took is remembered: long enough for a day's
/// connections, short enough to notice a server's upgrade.
const KNOWN_FOR: Duration = Duration::from_secs(24 * 60 * 60);
/// The most servers remembered so.
const MAX_KNOWN: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Exporter,
    EndPoint,
}

impl Kind {
    /// Its name in a GS2 header (IANA's channel-binding types).
    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Exporter => "tls-exporter",
            Self::EndPoint => "tls-server-end-point",
        }
    }
    fn other(self) -> Self {
        match self {
            Self::Exporter => Self::EndPoint,
            Self::EndPoint => Self::Exporter,
        }
    }
}

/// A TLS connection's bindings, each empty where it has none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Binding {
    exporter: Vec<u8>,
    end_point: Vec<u8>,
}

impl Binding {
    pub(super) fn of<S: std::io::Read + std::io::Write>(tls: &native_tls::TlsStream<S>) -> Self {
        Self {
            exporter: tls.tls_exporter().ok().flatten().unwrap_or_default(),
            end_point: tls
                .tls_server_end_point()
                .ok()
                .flatten()
                .unwrap_or_default(),
        }
    }
    #[cfg(test)]
    pub(crate) fn for_tests(exporter: &[u8], end_point: &[u8]) -> Self {
        Self {
            exporter: exporter.to_vec(),
            end_point: end_point.to_vec(),
        }
    }
    /// Whether there is none, so no -PLUS mechanism can be used.
    pub(crate) fn is_empty(&self) -> bool {
        self.exporter.is_empty() && self.end_point.is_empty()
    }
    /// The `tls-server-end-point` one, which NTLM's and Kerberos' Extended
    /// Protection expect whatever the TLS version.
    pub(crate) fn end_point(&self) -> &[u8] {
        &self.end_point
    }
    /// For a second sign-in on one connection: `tls-exporter` is for a
    /// single one (RFC 9266 §4.1).
    pub(crate) fn for_another_sign_in(self) -> Self {
        Self {
            exporter: Vec::new(),
            ..self
        }
    }
    pub(super) fn data(&self, kind: Kind) -> &[u8] {
        match kind {
            Kind::Exporter => &self.exporter,
            Kind::EndPoint => &self.end_point,
        }
    }
    /// Which one to give `server`; `None` where there is none.
    pub(super) fn choose(&self, server: &Server) -> Option<Kind> {
        let (retrying, scoped) = ATTEMPT.with_borrow(|a| match a {
            Some(attempt) => (attempt.retrying, true),
            None => (None, false),
        });
        let preferred = retrying.or_else(|| known(server)).unwrap_or(if scoped {
            Kind::Exporter
        } else {
            // Nobody would try the other.
            Kind::EndPoint
        });
        let kind = [preferred, preferred.other()]
            .into_iter()
            .find(|kind| !self.data(*kind).is_empty())?;
        ATTEMPT.with_borrow_mut(|a| {
            if let Some(attempt) = a {
                let other = !self.data(kind.other()).is_empty();
                attempt.tried = Some((server.clone(), kind, other));
            }
        });
        Some(kind)
    }
}

/// A server's name and port.
pub(super) type Server = (String, u16);

pub(super) fn server(host: &str, port: u16) -> Server {
    (host.trim_end_matches('.').to_ascii_lowercase(), port)
}

static KNOWN: Mutex<Option<HashMap<Server, (Kind, Instant)>>> = Mutex::new(None);

/// The binding `server` last took.
pub(super) fn known(server: &Server) -> Option<Kind> {
    let kept = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    kept.as_ref()?
        .get(server)
        .filter(|(_, at)| at.elapsed() < KNOWN_FOR)
        .map(|(kind, _)| *kind)
}

/// `server` took `kind`, and proved it knows the password (or its key).
pub(super) fn taken(server: Server, kind: Kind) {
    let mut kept = KNOWN.lock().unwrap_or_else(|e| e.into_inner());
    let map = kept.get_or_insert_with(HashMap::new);
    if map.len() >= MAX_KNOWN && !map.contains_key(&server) {
        let oldest = map.iter().min_by_key(|(_, (_, at))| *at);
        if let Some(oldest) = oldest.map(|(server, _)| server.clone()) {
            map.remove(&oldest);
        }
    }
    map.insert(server, (kind, Instant::now()));
}

/// The form of the password a server took, by server and user name; only of
/// passwords with two. Bounded and kept as `KNOWN` is.
type Forms = HashMap<(Server, String), (Form, Instant)>;
static KNOWN_FORMS: Mutex<Option<Forms>> = Mutex::new(None);

fn known_form(who: &(Server, String)) -> Option<Form> {
    let kept = KNOWN_FORMS.lock().unwrap_or_else(|e| e.into_inner());
    kept.as_ref()?
        .get(who)
        .filter(|(_, at)| at.elapsed() < KNOWN_FOR)
        .map(|(form, _)| *form)
}

fn forget_form(who: &(Server, String)) {
    let mut kept = KNOWN_FORMS.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(map) = kept.as_mut() {
        map.remove(who);
    }
}

/// Which form of the password to prove knowing to `server`, as `user`;
/// `differ`: it has two.
pub(super) fn password_form(server: &Server, user: &str, differ: bool) -> Form {
    if !differ {
        return Form::OpaqueString;
    }
    let who = (server.clone(), user.to_owned());
    let known = known_form(&who);
    ATTEMPT.with_borrow_mut(|a| {
        let Some(attempt) = a else {
            // Nobody would try the other: what was always sent.
            return known.unwrap_or(Form::SaslPrep);
        };
        let form = attempt.form.or(known).unwrap_or(Form::OpaqueString);
        attempt.password = Some((who, form));
        form
    })
}

/// The proof of the password goes to the server next.
pub(super) fn proven() {
    ATTEMPT.with_borrow_mut(|a| {
        if let Some(attempt) = a {
            attempt.proven = true;
        }
    });
}

/// The server answered the proof with its own signature: it took the
/// password, whatever comes after.
pub(super) fn proof_taken() {
    let password = ATTEMPT.with_borrow_mut(|a| {
        let attempt = a.as_mut()?;
        attempt.proof_taken = true;
        attempt.password.clone()
    });
    let Some((who, form)) = password else { return };
    let mut kept = KNOWN_FORMS.lock().unwrap_or_else(|e| e.into_inner());
    let map = kept.get_or_insert_with(HashMap::new);
    if map.len() >= MAX_KNOWN && !map.contains_key(&who) {
        let oldest = map.iter().min_by_key(|(_, (_, at))| *at);
        if let Some(oldest) = oldest.map(|(who, _)| who.clone()) {
            map.remove(&oldest);
        }
    }
    map.insert(who, (form, Instant::now()));
}

/// The sign-in `signing_in` is making on this thread.
#[derive(Default)]
struct Attempt {
    /// The binding to give this time, the other having failed.
    retrying: Option<Kind>,
    /// The form of the password to use this time, the other having failed.
    form: Option<Form>,
    /// Whose password was proven in which form, where it has two.
    password: Option<((Server, String), Form)>,
    /// The proof was sent, and the server took it.
    proven: bool,
    proof_taken: bool,
    /// What was given to whom, and whether there was another to give.
    tried: Option<(Server, Kind, bool)>,
    /// What the server said (`e=`), where it did.
    refusal: Option<String>,
}

thread_local! {
    static ATTEMPT: RefCell<Option<Attempt>> = const { RefCell::new(None) };
}

/// Keeps the reason a server gave for refusing (RFC 5802 §7's `e=`).
pub(super) fn refused(reason: &str) {
    ATTEMPT.with_borrow_mut(|a| {
        if let Some(attempt) = a {
            attempt.refusal = Some(reason.to_owned());
        }
    });
}

/// Whether a refusal is about who signs in, whatever the binding (RFC 5802
/// §7).
fn about_credentials(reason: &str) -> bool {
    [
        "invalid-proof",
        "unknown-user",
        "invalid-username-encoding",
        "invalid-encoding",
    ]
    .iter()
    .any(|known| reason.eq_ignore_ascii_case(known))
}

fn once<T>(
    retrying: Option<Kind>,
    form: Option<Form>,
    sign_in: impl Fn() -> Result<T>,
) -> (Result<T>, Attempt) {
    let attempt = Attempt {
        retrying,
        form,
        ..Attempt::default()
    };
    let outer = ATTEMPT.replace(Some(attempt));
    let result = sign_in();
    // One within another (a referral to another server) had its own tries.
    let outer = outer.map(|outer| Attempt {
        tried: None,
        password: None,
        ..outer
    });
    (result, ATTEMPT.replace(outer).unwrap_or_default())
}

impl Attempt {
    fn about_credentials(&self) -> bool {
        self.refusal.as_deref().is_some_and(about_credentials)
    }
    fn about_binding(&self) -> bool {
        let refusal = self.refusal.as_deref().unwrap_or_default();
        refusal.to_ascii_lowercase().contains("channel-binding")
    }
    /// The binding to give next, where this one failed and isn't known to
    /// work. One that was is asked afresh next time: the server may have
    /// changed.
    fn other_binding(&self) -> Option<Kind> {
        let (server, kind, other) = self.tried.as_ref()?;
        if known(server) == Some(*kind) {
            if let Some(map) = &mut *KNOWN.lock().unwrap_or_else(|e| e.into_inner()) {
                map.remove(server);
            }
            return None;
        }
        (*other && !self.about_credentials()).then(|| kind.other())
    }
    /// The form of the password to try next, where the server refused the
    /// proof made with this one. As for bindings, one that used to work is
    /// only forgotten: the password is more likely to be wrong.
    fn other_form(&self) -> Option<Form> {
        let (who, form) = self.password.as_ref()?;
        let refusal = self.refusal.as_deref().unwrap_or_default();
        let other_reason = self.about_binding() || refusal.eq_ignore_ascii_case("unknown-user");
        if !self.proven || self.proof_taken || other_reason {
            return None;
        }
        if known_form(who) == Some(*form) {
            forget_form(who);
            return None;
        }
        Some(form.other())
    }
}

/// Connects and signs in with `sign_in`; where that fails, again with the
/// password's other form, or the other channel binding, or both, each only
/// where there is one and it isn't known which the server takes. Three times
/// at most.
pub(crate) fn signing_in<T>(sign_in: impl Fn() -> Result<T>) -> Result<T> {
    let (result, first) = once(None, None, &sign_in);
    let Err(error) = result else { return result };
    let given = first.tried.as_ref().map(|(_, kind, _)| *kind);
    let known = first.password.as_ref().map(|(who, _)| known_form(who));
    // The form this server is known to take, for the other binding too.
    let kept_form = known.flatten();
    let (binding, form) = (first.other_binding(), first.other_form());
    match (form, binding) {
        (None, None) => Err(error),
        (Some(form), binding) => {
            let (result, second) = once(given, Some(form), &sign_in);
            if result.is_ok() {
                return result;
            }
            match binding.filter(|_| !second.about_credentials() && !second.proof_taken) {
                Some(kind) => once(Some(kind), Some(form), &sign_in).0.map_err(|_| error),
                None => Err(error),
            }
        }
        (None, Some(kind)) => {
            let (result, second) = once(Some(kind), kept_form, &sign_in);
            let Err(again) = result else { return result };
            // The one that isn't about the binding.
            let error = if first.about_binding() { again } else { error };
            match second.other_form().filter(|_| kept_form.is_none()) {
                Some(form) => once(Some(kind), Some(form), &sign_in).0.map_err(|_| error),
                None => Err(error),
            }
        }
    }
}
