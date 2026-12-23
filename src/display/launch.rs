//! What Picacho was opened to do: write to a `mailto:` address (Picacho as
//! the default email app), show an email file (.eml or Outlook .msg), start
//! a message with files attached (`attach:` and a path: a phone's Share
//! sheet), or take what macOS's Share menu left (`picacho://share`, whose
//! files the window collects from the App Group container: `manage::shares`).
//! These come from the command line, from a later launch (passed on by
//! `instance`), from the background process handover file (`pending-launch.json`),
//! or from the system (macOS's open-URL and open-file events), and wait here
//! until the main window takes them.
use std::path::{Path, PathBuf};
use std::sync::Mutex;

static REQUESTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Where a new request is told: the window's, which takes it.
static WAKE: Mutex<Option<futures::channel::mpsc::UnboundedSender<()>>> = Mutex::new(None);

/// The longest request kept: a `mailto:` with a body, or a long path.
pub const MAX_REQUEST: usize = 8 * 1024;
/// Before a notification's target (`notify::Target`'s JSON): one tapped,
/// or its Reply pressed, while Picacho ran in the background, which
/// starts the window with it.
pub const NOTIFICATION: &str = "notification:";
/// Private handover file inside the data directory used when the background
/// process (`resident`) hands queued requests to the newly started main
/// window without exposing addresses, bodies or notification targets in
/// command-line arguments.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
const PENDING_FILE: &str = "pending-launch.json";

/// Whether `arg` is something Picacho opens: a `mailto:` address, an
/// email file's path (.eml or .msg), or a `file:` URL of one. Returns it as kept.
pub fn request(arg: &str) -> Option<String> {
    let arg = arg.trim();
    if arg.is_empty() || arg.len() > MAX_REQUEST || arg.contains(['\n', '\r']) {
        return None;
    }
    if arg
        .get(..7)
        .is_some_and(|p| p.eq_ignore_ascii_case("mailto:"))
    {
        return Some(arg.to_owned());
    }
    if crate::manage::widgets::WidgetAction::parse(arg).is_some() {
        return Some(arg.to_owned());
    }
    // The Share extension's link names no file: it only says to look in the
    // App Group container, whose shares any link may have Picacho take (it
    // starts messages; nothing is sent).
    #[cfg(target_os = "macos")]
    if crate::manage::shares::is_link(arg) {
        return Some(crate::manage::shares::LINK.to_owned());
    }
    if let Some(target) = arg.strip_prefix(NOTIFICATION) {
        // Opens a message (or a digest, or a reminder's event or task), or
        // starts a reply to it, at most: anyone who can start Picacho (any
        // program, a link) may ask for this, so never a button that changes
        // mail (Archive, Delete, Mark as Read), which notifications' own
        // buttons do where they're pressed.
        return serde_json::from_str::<super::notify::Target>(target)
            .ok()
            .filter(super::notify::Target::opens_only)
            .map(|_| arg.to_owned());
    }
    if let Some(path) = arg.strip_prefix("attach:") {
        // A phone's Share sheet. On a computer, anyone who can start
        // Picacho could otherwise have any file of yours attached to a
        // message unseen.
        if !cfg!(any(target_os = "android", target_os = "ios")) {
            return None;
        }
        let path = Path::new(path);
        return path.is_file().then(|| format!("attach:{}", path.display()));
    }
    let path = match arg.get(..7) {
        #[cfg(not(target_family = "wasm"))]
        Some(p) if p.eq_ignore_ascii_case("file://") => {
            url::Url::parse(arg).ok()?.to_file_path().ok()?
        }
        _ => match arg.strip_prefix("file:") {
            Some(p) => PathBuf::from(p),
            None => PathBuf::from(arg),
        },
    };
    let email_file = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("eml") || e.eq_ignore_ascii_case("msg"));
    (email_file && path.is_file()).then(|| {
        let path = crate::sys::fs::canonicalize(&path).unwrap_or(path);
        format!("file:{}", path.display())
    })
}

/// What the command line asked to open: a data directory (`--data-dir`),
/// a profile or the Profile Manager (`--profile <name>`,
/// `--profile-manager`), and the requests (`request`).
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
#[derive(Debug, Default)]
pub struct Args {
    pub data_dir: Option<PathBuf>,
    pub profiles: crate::manage::profiles::Asked,
    pub requests: Vec<String>,
}

/// Ends the options: every argument after it is something to open, never
/// a flag (a file's association passes its path after it).
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub const END_OF_OPTIONS: &str = "--";

/// Opens the one link that follows (a `mailto:` or `picacho:` link, never
/// a file), and reads nothing after it: what Windows' link associations
/// run, as Windows puts a link in their command without escaping its
/// quotes, so the link could otherwise end and arguments of its own (a
/// `--data-dir`) follow.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub const LINK_FLAG: &str = "--link";

/// Parses OS command-line arguments (after argv[0]), extracting an optional
/// `--data-dir <dir>` and `--profile <name>` without feeding the flags or
/// their values into [`request`], and safely skipping non-UTF-8 arguments
/// instead of panicking. After `--` only requests are read; after
/// `--link <link>` nothing more.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub fn parse_args(args: impl IntoIterator<Item = std::ffi::OsString>) -> Args {
    use crate::manage::profiles::{MANAGER_FLAG, PROFILE_FLAG};
    let mut data_dir = None;
    let mut profiles = crate::manage::profiles::Asked::default();
    let mut requests = Vec::new();
    let mut iter = args.into_iter().peekable();
    while let Some(arg) = iter.next() {
        if arg == std::ffi::OsStr::new(END_OF_OPTIONS) {
            requests.extend(iter.filter_map(|a| a.to_str().and_then(request)));
            break;
        }
        if arg == std::ffi::OsStr::new(LINK_FLAG) {
            if let Some(link) = iter
                .next()
                .and_then(|a| a.to_str().and_then(request))
                .filter(|r| !r.starts_with("file:"))
            {
                requests.push(link);
            }
            break;
        }
        if arg == std::ffi::OsStr::new(super::resident::DATA_DIR_FLAG) {
            if let Some(dir) = iter.next() {
                data_dir = Some(PathBuf::from(dir));
            }
            continue;
        }
        if arg == std::ffi::OsStr::new(PROFILE_FLAG) || arg == std::ffi::OsStr::new("-P") {
            let name = iter
                // A name, not another flag nor something to open.
                .next_if(|next| {
                    next.to_str()
                        .is_some_and(|n| !n.starts_with('-') && request(n).is_none())
                })
                .and_then(|n| n.into_string().ok())
                .map(|n| n.trim().to_owned())
                .filter(|n| !n.is_empty());
            match name {
                Some(name) => profiles.profile = Some(name),
                // `-P` alone, as other mail apps take it: the manager.
                None => profiles.manager = true,
            }
            continue;
        }
        if arg == std::ffi::OsStr::new(MANAGER_FLAG) {
            profiles.manager = true;
            continue;
        }
        if arg == std::ffi::OsStr::new("--widget") {
            requests.push("picacho://widget/panel".to_owned());
            continue;
        }
        if let Some(s) = arg.to_str()
            && let Some(req) = request(s)
        {
            requests.push(req);
        }
    }
    Args {
        data_dir,
        profiles,
        requests,
    }
}

/// Persists queued launch requests into a private file inside `dir`
/// (`0600` on Unix, atomic rename) so the background process can hand them
/// over to the newly spawned window process without putting private URLs or
/// notification payloads in process command-line arguments.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub fn save_pending(dir: &Path, requests: &[String]) -> std::io::Result<()> {
    if requests.is_empty() {
        return Ok(());
    }
    let path = dir.join(PENDING_FILE);
    let mut all: Vec<String> = crate::sys::fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    for r in requests {
        if let Some(valid) = pending_request(r) {
            all.push(valid);
        }
    }
    if all.is_empty() {
        return Ok(());
    }
    let json = serde_json::to_vec(&all)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    let partial = dir.join(format!("{PENDING_FILE}.partial"));
    {
        use std::io::Write as _;
        let mut opts = crate::sys::fs::OpenOptions::new();
        opts.create(true).write(true).truncate(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt as _;
            opts.mode(0o600);
        }
        let mut file = opts.open(&partial)?;
        file.write_all(&json)?;
        file.sync_all()?;
    }
    crate::sys::fs::rename(&partial, &path)
}

/// Reads and immediately removes any requests handed over by the background
/// process via [`save_pending`], re-validating every entry.
#[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
pub fn load_pending(dir: &Path) -> Vec<String> {
    let path = dir.join(PENDING_FILE);
    let Ok(bytes) = crate::sys::fs::read(&path) else {
        return Vec::new();
    };
    let _ = crate::sys::fs::remove_file(&path);
    serde_json::from_slice::<Vec<String>>(&bytes)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|r| pending_request(&r))
        .collect()
}

/// `r` as the handover file keeps it, checked again: what `request`
/// takes, or a new message the command line asked for (`picacho compose`,
/// which only the socket takes: `automation::COMPOSE_REQUEST`).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn pending_request(r: &str) -> Option<String> {
    if let Some(compose) = crate::manage::automation::Compose::from_request(r) {
        return Some(compose.to_request());
    }
    request(r.strip_prefix("file:").unwrap_or(r))
}

/// Whether `request` is the Share extension's (`picacho://share`, as
/// `request` keeps it): the window then takes the shares waiting. Only on
/// macOS, the one system with that extension on this side.
pub fn is_shares(request: &str) -> bool {
    #[cfg(target_os = "macos")]
    {
        request == crate::manage::shares::LINK
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = request;
        false
    }
}

/// Asks the window to take what macOS's Share extension left, if anything
/// waits: when the window opens or is brought forward, should the extension
/// not have been able to open Picacho itself.
#[cfg(target_os = "macos")]
pub fn push_waiting_shares() {
    if !crate::manage::shares::waiting() {
        return;
    }
    let queued = REQUESTS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .iter()
        .any(|r| is_shares(r));
    if !queued {
        push(crate::manage::shares::LINK.to_owned());
    }
}

/// Keeps a request for the main window.
pub fn push(request: String) {
    REQUESTS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .push(request);
    if let Some(wake) = WAKE.lock().unwrap_or_else(|e| e.into_inner()).as_ref() {
        let _ = wake.unbounded_send(());
    }
}

/// New requests from now on, for the window to `take`. A window opened
/// later takes them over.
pub fn wakes() -> futures::channel::mpsc::UnboundedReceiver<()> {
    let (sender, receiver) = futures::channel::mpsc::unbounded();
    *WAKE.lock().unwrap_or_else(|e| e.into_inner()) = Some(sender);
    receiver
}

/// The requests waiting, oldest first.
pub fn take() -> Vec<String> {
    std::mem::take(&mut *REQUESTS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// macOS's open-URL events: `mailto:` and email files are kept here,
/// sign-in callbacks go to the browser sign-in.
pub fn opened(urls: Vec<String>) {
    let (mine, others): (Vec<String>, Vec<String>) =
        urls.into_iter().partition(|u| request(u).is_some());
    for u in mine {
        if let Some(r) = request(&u) {
            push(r);
        }
    }
    crate::sync::oauth::opened(others);
}

/// What a link the system opened Picacho with asks the window for: a
/// `mailto:` address, or a widget's `picacho://widget/…` link. Never a file,
/// a notification or `attach:`, which come from Picacho's own side (any app
/// or web page can open a link).
#[cfg(any(target_os = "ios", test))]
pub fn link_request(url: &str) -> Option<String> {
    request(url).filter(|r| {
        r.get(..7)
            .is_some_and(|p| p.eq_ignore_ascii_case("mailto:"))
            || crate::manage::widgets::WidgetAction::parse(r).is_some()
    })
}

/// A link iOS opened Picacho with (its email files come copied, through
/// `picacho_ios_launch`): `mailto:` and widgets' links are kept for the
/// window; the rest go to a browser sign-in waiting for its redirect.
#[cfg(target_os = "ios")]
pub fn opened_link(url: String) {
    match link_request(&url) {
        Some(r) => push(r),
        None => crate::sync::oauth::opened(vec![url]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn links_from_anywhere_ask_only_for_mail_and_widgets() {
        assert_eq!(
            link_request("mailto:ana@example.com?subject=Hi").as_deref(),
            Some("mailto:ana@example.com?subject=Hi")
        );
        assert_eq!(
            link_request("MAILTO:ana@example.com").as_deref(),
            Some("MAILTO:ana@example.com")
        );
        assert!(link_request("picacho://widget/compose").is_some());
        // Sign-in redirects aren't the window's.
        assert_eq!(link_request("picacho://callback?code=1&state=2"), None);
        assert_eq!(link_request("tech.pinal.picacho:/oauth?code=1"), None);
        // Nor files, notifications or attachments, whatever the link says.
        let dir = crate::sys::temp_dir().join(format!("picacho-link-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let eml = dir.join("note.eml");
        crate::sys::fs::write(&eml, "Subject: Hi\r\n\r\nHello").unwrap();
        let file_url = url::Url::from_file_path(&eml).unwrap().to_string();
        assert!(request(&file_url).is_some());
        assert_eq!(link_request(&file_url), None);
        assert_eq!(link_request(eml.to_str().unwrap()), None);
        assert_eq!(link_request(&format!("attach:{}", eml.display())), None);
        let notification = format!(
            "{NOTIFICATION}{}",
            serde_json::to_string(&super::super::notify::Target {
                account: "a".into(),
                mailbox: crate::manage::model::Folder::Inbox.into(),
                message: Some("m".into()),
                messages: vec![],
                action: None,
                join: None,
                link: None,
                reminder: None,
            })
            .unwrap()
        );
        assert!(request(&notification).is_some());
        assert_eq!(link_request(&notification), None);
        assert_eq!(link_request("mailto:a@b\nc"), None);
        assert_eq!(
            link_request(&format!("mailto:{}", "a".repeat(MAX_REQUEST))),
            None
        );
        crate::sys::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn mailto_and_email_files_are_requests() {
        assert_eq!(
            request("MAILTO:a@example.com?subject=Hi").as_deref(),
            Some("MAILTO:a@example.com?subject=Hi")
        );
        assert_eq!(
            request("picacho://widget/inbox").as_deref(),
            Some("picacho://widget/inbox")
        );
        assert_eq!(
            request("picacho://widget/calendar").as_deref(),
            Some("picacho://widget/calendar")
        );
        assert_eq!(
            request("picacho://widget/compose?account=a1").as_deref(),
            Some("picacho://widget/compose?account=a1")
        );
        assert_eq!(request("picacho://callback?code=xyz"), None);
        // The macOS Share extension's link, kept as one request whatever
        // share it names.
        let share = format!("picacho://share/{}", uuid::Uuid::new_v4());
        assert_eq!(
            request(&share).as_deref(),
            cfg!(target_os = "macos").then_some("picacho://share")
        );
        assert_eq!(request("picacho://share/../x"), None);
        assert_eq!(request("https://example.com"), None);
        assert_eq!(request("mailto:a@b\nc"), None);
        assert!(
            request(r#"notification:{"account":"a","mailbox":"x"}"#).is_none(),
            "not a target"
        );
        // A notification target opens or replies, never changes mail.
        let target = |action: Option<&str>| {
            format!(
                "{NOTIFICATION}{}",
                serde_json::to_string(&super::super::notify::Target {
                    account: "a".into(),
                    mailbox: crate::manage::model::Folder::Inbox.into(),
                    message: Some("m".into()),
                    messages: vec![],
                    action: action.map(str::to_owned),
                    join: None,
                    link: None,
                    reminder: None,
                })
                .unwrap()
            )
        };
        assert!(request(&target(None)).is_some());
        assert!(request(&target(Some("reply"))).is_some());
        for action in ["trash", "archive", "read", "delete"] {
            assert!(request(&target(Some(action))).is_none(), "{action}");
        }
        // A reminder's event or task, and a digest, only open.
        assert!(request(&target(Some("event:2026-12-02||standup@x"))).is_some());
        assert!(request(&target(Some("task:t1"))).is_some());
        assert!(request(&target(Some("digest:2026-12-02|today|a"))).is_some());
        assert!(request(&target(Some("event:2026-12-02|x|standup"))).is_none());
        assert!(request(&target(Some("task:"))).is_none());
        let dir = crate::sys::temp_dir().join(format!("picacho-launch-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let eml = dir.join("note.eml");
        let msg = dir.join("outlook.msg");
        crate::sys::fs::write(&eml, "Subject: Hi\r\n\r\nHello").unwrap();
        crate::sys::fs::write(&msg, b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1").unwrap();
        let eml_req = request(eml.to_str().unwrap()).unwrap();
        assert!(eml_req.starts_with("file:"));
        // Idempotent when forwarded over IPC (`open file:/path/to/note.eml`).
        assert_eq!(request(&eml_req).as_deref(), Some(eml_req.as_str()));
        let msg_req = request(msg.to_str().unwrap()).unwrap();
        assert!(msg_req.starts_with("file:"));
        assert_eq!(request(&msg_req).as_deref(), Some(msg_req.as_str()));
        assert_eq!(request(dir.join("missing.eml").to_str().unwrap()), None);
        assert_eq!(request(dir.join("missing.msg").to_str().unwrap()), None);
        // Files are attached from a phone's Share sheet only.
        let attach = format!("attach:{}", eml.display());
        assert_eq!(
            request(&attach).is_some(),
            cfg!(any(target_os = "android", target_os = "ios"))
        );
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
    #[test]
    fn parse_args_extracts_data_dir_and_requests() {
        let dir = crate::sys::temp_dir().join(format!("picacho-args-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let msg = dir.join("sample.msg");
        crate::sys::fs::write(&msg, b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1").unwrap();
        let args = vec![
            std::ffi::OsString::from(super::super::resident::DATA_DIR_FLAG),
            dir.as_os_str().to_owned(),
            std::ffi::OsString::from("mailto:bo@example.com"),
            msg.as_os_str().to_owned(),
            std::ffi::OsString::from("--widget"),
            std::ffi::OsString::from("--ignored"),
            std::ffi::OsString::from("--profile"),
            std::ffi::OsString::from("Work"),
        ];
        let parsed = parse_args(args);
        let (chosen, reqs) = (parsed.data_dir, parsed.requests);
        assert_eq!(parsed.profiles.profile.as_deref(), Some("Work"));
        assert!(!parsed.profiles.manager);
        assert!(
            parse_args(vec![std::ffi::OsString::from("-P")])
                .profiles
                .manager
        );
        assert!(
            parse_args(vec![std::ffi::OsString::from("--profile-manager")])
                .profiles
                .manager
        );
        assert_eq!(chosen.as_deref(), Some(dir.as_path()));
        assert_eq!(reqs.len(), 3);
        assert_eq!(reqs[0], "mailto:bo@example.com");
        assert!(reqs[1].starts_with("file:") && reqs[1].ends_with("sample.msg"));
        assert_eq!(reqs[2], "picacho://widget/panel");
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    /// What a link association's command gets when the link had quotes in
    /// it (Windows doesn't escape them): no flag of the link's own is read.
    #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
    #[test]
    fn links_and_files_after_their_markers_bring_no_flags() {
        let os = |v: &[&str]| v.iter().map(std::ffi::OsString::from).collect::<Vec<_>>();
        let parsed = parse_args(os(&[
            LINK_FLAG,
            "mailto:bo@example.com",
            "--data-dir",
            r"\\attacker\share",
            "--profile",
            "Work",
            "mailto:other@example.com",
        ]));
        assert_eq!(parsed.data_dir, None);
        assert_eq!(parsed.profiles.profile, None);
        assert_eq!(parsed.requests, vec!["mailto:bo@example.com".to_owned()]);
        let parsed = parse_args(os(&[
            END_OF_OPTIONS,
            "mailto:bo@example.com",
            "--data-dir",
            "/tmp",
            "--widget",
            "-P",
        ]));
        assert_eq!(parsed.data_dir, None);
        assert!(!parsed.profiles.manager);
        assert_eq!(parsed.requests, vec!["mailto:bo@example.com".to_owned()]);
        // A link's place takes no file.
        let dir = crate::sys::temp_dir().join(format!("picacho-link-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let eml = dir.join("a.eml");
        crate::sys::fs::write(&eml, "Subject: A\r\n\r\nBody").unwrap();
        let parsed = parse_args(vec![LINK_FLAG.into(), eml.as_os_str().to_owned()]);
        assert!(parsed.requests.is_empty());
        let parsed = parse_args(vec![END_OF_OPTIONS.into(), eml.as_os_str().to_owned()]);
        assert_eq!(parsed.requests.len(), 1);
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }

    #[cfg(not(any(target_os = "android", target_os = "ios", target_family = "wasm")))]
    #[test]
    fn pending_handover_round_trips_and_clears_file() {
        let dir = crate::sys::temp_dir().join(format!("picacho-pending-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir).unwrap();
        let eml = dir.join("a.eml");
        crate::sys::fs::write(&eml, "Subject: A\r\n\r\nBody").unwrap();
        let file_req = request(eml.to_str().unwrap()).unwrap();
        save_pending(&dir, &["mailto:one@example.com".into(), file_req.clone()]).unwrap();
        save_pending(&dir, &["mailto:two@example.com".into()]).unwrap();
        let loaded = load_pending(&dir);
        assert_eq!(
            loaded,
            vec![
                "mailto:one@example.com".to_owned(),
                file_req,
                "mailto:two@example.com".to_owned()
            ]
        );
        assert!(!dir.join(PENDING_FILE).exists());
        assert!(load_pending(&dir).is_empty());
        // A new message the command line asked for is handed over too,
        // with its files; never from a link or the command line itself.
        let compose = crate::manage::automation::Compose {
            to: vec!["ana@example.com".into()],
            subject: "Notes".into(),
            attachments: vec![eml.clone()],
            ..Default::default()
        }
        .checked()
        .unwrap()
        .to_request();
        assert_eq!(request(&compose), None);
        assert!(
            parse_args(vec![std::ffi::OsString::from(&compose)])
                .requests
                .is_empty()
        );
        save_pending(&dir, std::slice::from_ref(&compose)).unwrap();
        assert_eq!(load_pending(&dir), vec![compose]);
        let _ = crate::sys::fs::remove_dir_all(&dir);
    }
}
