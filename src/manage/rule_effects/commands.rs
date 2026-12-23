//! Commands rules run (`RuleAction::RunCommand`), on desktops.
//!
//! A command is split into words as a shell would (quotes, backslashes)
//! but run without one: nothing in it is expanded, and nothing a message
//! says reaches its words. What the message says is in its environment
//! (`PICACHO_FROM`, `PICACHO_SUBJECT`…, see `environment`) and its source
//! is on its input; its output is discarded. Each runs for
//! `TIMEOUT` at most, `WORKERS` at a time, queued (up to `QUEUE`) so
//! rules never wait for them.
//!
//! Rules are shared between computers (Settings → Backup & Sync), so a
//! command runs only once allowed on this computer: saving the rule here
//! allows it, and a rule that came from elsewhere asks first. The commands
//! allowed are kept, as digests, in a preference that is never shared.
use crate::manage::{
    model::{Account, Mail},
    organize::Rule,
    store::Store,
};
use anyhow::{Context, Result, anyhow, ensure};
use std::time::Duration;

/// Whether commands run on this system at all: not on phones.
pub const AVAILABLE: bool = cfg!(not(any(target_os = "android", target_os = "ios")));
/// The preference holding the commands allowed on this computer (a JSON
/// list of digests). Not among the shared settings (`settings_sync`).
pub const APPROVED_PREFERENCE: &str = "rule_commands";
/// The most commands remembered as allowed.
const MAX_APPROVED: usize = 256;
/// The largest message source given to a command's input.
pub const MAX_INPUT: usize = 16 << 20;
/// The most input held for commands waiting their turn, all together;
/// past it, more are refused.
const MAX_QUEUED_INPUT: usize = 64 << 20;
/// How long a command may run before it is stopped.
const TIMEOUT: Duration = Duration::from_secs(60);
/// How many commands wait their turn at most; more are refused.
const QUEUE: usize = 64;

/// The input held by commands waiting their turn.
static QUEUED_INPUT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
/// How many run at once.
const WORKERS: usize = 2;
/// The longest value put in a command's environment.
const MAX_VALUE: usize = 2048;

/// `command` split into words, as a POSIX shell splits them: spaces
/// between words, single quotes taken as they are, double quotes with
/// backslash escapes for `"`, `\`, `$` and `` ` ``, and a backslash
/// outside quotes taking the next character. On Windows, where paths are
/// written with backslashes, a backslash is itself except before a `"`
/// inside double quotes. `None` for an unfinished quote or escape, or a
/// NUL.
pub fn split(command: &str) -> Option<Vec<String>> {
    if command.contains('\0') {
        return None;
    }
    let mut words = Vec::new();
    let mut word = String::new();
    let mut started = false;
    let mut chars = command.chars();
    while let Some(c) = chars.next() {
        match c {
            c if c.is_whitespace() => {
                if started {
                    words.push(std::mem::take(&mut word));
                    started = false;
                }
            }
            '\'' => {
                started = true;
                loop {
                    match chars.next()? {
                        '\'' => break,
                        c => word.push(c),
                    }
                }
            }
            '"' => {
                started = true;
                loop {
                    match chars.next()? {
                        '"' => break,
                        '\\' if cfg!(windows) => match chars.clone().next() {
                            Some('"') => {
                                chars.next();
                                word.push('"');
                            }
                            _ => word.push('\\'),
                        },
                        '\\' => match chars.next()? {
                            c @ ('"' | '\\' | '$' | '`') => word.push(c),
                            '\n' => {}
                            c => {
                                word.push('\\');
                                word.push(c);
                            }
                        },
                        c => word.push(c),
                    }
                }
            }
            '\\' if cfg!(windows) => {
                started = true;
                word.push('\\');
            }
            '\\' => {
                started = true;
                match chars.next()? {
                    '\n' => {}
                    c => word.push(c),
                }
            }
            c => {
                started = true;
                word.push(c);
            }
        }
    }
    if started {
        words.push(word);
    }
    Some(words)
}

/// What a command is remembered by when allowed.
fn digest(command: &str) -> String {
    use sha2::Digest as _;
    sha2::Sha256::digest(command.trim().as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn load(store: &Store) -> Vec<String> {
    store
        .preference(APPROVED_PREFERENCE)
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save(store: &Store, approved: &[String]) {
    if let Ok(json) = serde_json::to_string(approved)
        && let Err(e) = store.set_preference(APPROVED_PREFERENCE, &json)
    {
        eprintln!("Picacho: couldn't keep the commands allowed: {e:#}");
    }
}

/// Whether `command` was allowed on this computer.
pub fn approved(store: &Store, command: &str) -> bool {
    let d = digest(command);
    load(store).contains(&d)
}

/// Allows `commands` on this computer.
pub fn approve<'a>(store: &Store, commands: impl IntoIterator<Item = &'a str>) {
    let mut approved = load(store);
    let before = approved.clone();
    for c in commands {
        let d = digest(c);
        approved.retain(|a| *a != d);
        approved.push(d);
    }
    // The longest unused go first.
    if approved.len() > MAX_APPROVED {
        let extra = approved.len() - MAX_APPROVED;
        approved.drain(..extra);
    }
    if approved != before {
        save(store, &approved);
    }
}

/// Forgets allowed commands no rule runs any longer, so one removed and
/// later brought back by another computer asks again.
pub fn forget_unused(store: &Store, rules: &[Rule]) {
    let used: Vec<String> = rules.iter().flat_map(Rule::commands).map(digest).collect();
    let mut approved = load(store);
    let before = approved.len();
    approved.retain(|a| used.contains(a));
    if approved.len() != before {
        save(store, &approved);
    }
}

/// A value for a command's environment: one line, at most `MAX_VALUE`
/// bytes.
fn env_value(text: &str) -> String {
    let mut out = String::with_capacity(text.len().min(MAX_VALUE));
    for c in text.chars() {
        let c = if c.is_control() { ' ' } else { c };
        if out.len() + c.len_utf8() > MAX_VALUE {
            break;
        }
        out.push(c);
    }
    out
}

/// What a command is told of `m` (of account `a`), as environment
/// variables. `direction`: `incoming` or `sent`.
pub fn environment(a: &Account, m: &Mail, direction: &str) -> Vec<(String, String)> {
    let date = chrono::DateTime::from_timestamp(m.date, 0)
        .map(|d| d.to_rfc3339())
        .unwrap_or_default();
    [
        ("PICACHO_DIRECTION", direction.to_owned()),
        ("PICACHO_ACCOUNT", a.email.clone()),
        ("PICACHO_ACCOUNT_ID", a.id.clone()),
        ("PICACHO_MESSAGE_ID", m.message_id.clone()),
        ("PICACHO_FROM", m.from.to_string()),
        ("PICACHO_SENDER", m.sender.to_string()),
        ("PICACHO_TO", m.to.to_string()),
        ("PICACHO_CC", m.cc().to_owned()),
        ("PICACHO_SUBJECT", m.subject.clone()),
        ("PICACHO_DATE", date),
        ("PICACHO_FOLDER", m.folder.key().to_owned()),
        ("PICACHO_SIZE", m.size.to_string()),
    ]
    .into_iter()
    .map(|(k, v)| (k.to_owned(), env_value(&v)))
    .collect()
}

/// A command to run.
#[derive(Debug)]
pub struct Job {
    program: String,
    args: Vec<String>,
    env: Vec<(String, String)>,
    input: Option<Vec<u8>>,
}
impl Job {
    /// `command`, split into its words, with `env` and `input`.
    pub fn new(command: &str, env: Vec<(String, String)>, input: Option<Vec<u8>>) -> Result<Self> {
        ensure!(
            command.len() <= crate::manage::organize::MAX_COMMAND_LEN,
            t!("manage-organize-the-command-isnt-valid")
        );
        let mut words = split(command)
            .filter(|w| !w.is_empty())
            .with_context(|| t!("manage-organize-the-command-isnt-valid"))?
            .into_iter();
        let program = words
            .next()
            .with_context(|| t!("manage-organize-the-command-isnt-valid"))?;
        Ok(Self {
            program,
            args: words.collect(),
            env,
            input: input.filter(|i| i.len() <= MAX_INPUT),
        })
    }
    fn input_len(&self) -> usize {
        self.input.as_ref().map_or(0, Vec::len)
    }
}

/// Queues `job` to run as soon as a worker is free.
pub fn start(job: Job) -> Result<()> {
    use std::sync::atomic::Ordering;
    use std::sync::mpsc::TrySendError;
    ensure!(AVAILABLE, t!("manage-organize-commands-arent-run-here"));
    let size = job.input_len();
    let held = QUEUED_INPUT.fetch_add(size, Ordering::SeqCst);
    let queued = if held + size > MAX_QUEUED_INPUT {
        Err(anyhow!(t!("rule-effects-too-many-commands")))
    } else {
        queue().try_send(job).map_err(|e| match e {
            TrySendError::Full(_) | TrySendError::Disconnected(_) => {
                anyhow!(t!("rule-effects-too-many-commands"))
            }
        })
    };
    if queued.is_err() {
        QUEUED_INPUT.fetch_sub(size, Ordering::SeqCst);
    }
    queued
}

/// The queue the workers take jobs from, started on first use.
fn queue() -> std::sync::mpsc::SyncSender<Job> {
    use std::sync::{Arc, LazyLock, Mutex, mpsc};
    static QUEUE_TX: LazyLock<mpsc::SyncSender<Job>> = LazyLock::new(|| {
        let (tx, rx) = mpsc::sync_channel::<Job>(QUEUE);
        let rx = Arc::new(Mutex::new(rx));
        for n in 0..WORKERS {
            let rx = rx.clone();
            let spawned = crate::sys::thread::Builder::new()
                .name(format!("rule-command-{n}"))
                .spawn(move || {
                    loop {
                        // Held only while taking a job.
                        let job = rx.lock().unwrap_or_else(|e| e.into_inner()).recv();
                        let Ok(job) = job else {
                            return;
                        };
                        QUEUED_INPUT
                            .fetch_sub(job.input_len(), std::sync::atomic::Ordering::SeqCst);
                        let program = job.program.clone();
                        match run(job) {
                            Ok(Some(0)) => {}
                            Ok(code) => eprintln!(
                                "Picacho: a rule's command ({program}) ended with {}",
                                code.map_or_else(
                                    || "a signal".to_owned(),
                                    |c| format!("status {c}")
                                )
                            ),
                            Err(e) => {
                                eprintln!("Picacho: a rule's command ({program}) failed: {e:#}")
                            }
                        }
                    }
                });
            if let Err(e) = spawned {
                eprintln!("Picacho: couldn't start running rules' commands: {e}");
            }
        }
        tx
    });
    QUEUE_TX.clone()
}

/// Runs `job` to its end (or `TIMEOUT`, when it is stopped), feeding it
/// its input; its exit status.
pub fn run(mut job: Job) -> Result<Option<i32>> {
    run_for(&mut job, TIMEOUT)
}

fn run_for(job: &mut Job, timeout: Duration) -> Result<Option<i32>> {
    use std::io::Write as _;
    use std::process::{Command, Stdio};
    let mut command = Command::new(&job.program);
    command
        .args(&job.args)
        .envs(job.env.iter().map(|(k, v)| (k, v)))
        .stdin(if job.input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        // No console window flashing up.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().with_context(|| {
        t!(
            "rule-effects-command-didnt-start",
            program = job.program.clone()
        )
    })?;
    // Written from a thread of its own: a command that doesn't read its
    // input mustn't hold this one up. Stopped, its pipe closes and the
    // write ends.
    let writer = match (child.stdin.take(), job.input.take()) {
        (Some(mut stdin), Some(input)) => Some(crate::sys::thread::spawn(move || {
            let _ = stdin.write_all(&input);
        })),
        _ => None,
    };
    let deadline = web_time::Instant::now() + timeout;
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break Ok(status.code());
        }
        if web_time::Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            break Err(anyhow!(t!(
                "rule-effects-command-took-too-long",
                program = job.program.clone()
            )));
        }
        crate::sys::thread::sleep(Duration::from_millis(50));
    };
    if let Some(writer) = writer {
        let _ = writer.join();
    }
    status
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(not(windows))]
    #[test]
    fn commands_split_as_a_shell_would_without_expanding() {
        let w = |s: &str| split(s).map(|v| v.into_iter().collect::<Vec<_>>());
        assert_eq!(
            w("notify-send 'New mail' \"from \\\"Ann\\\"\" a\\ b $HOME"),
            Some(vec![
                "notify-send".into(),
                "New mail".into(),
                "from \"Ann\"".into(),
                "a b".into(),
                "$HOME".into()
            ])
        );
        assert_eq!(w("  ''  x "), Some(vec![String::new(), "x".into()]));
        assert_eq!(
            w("a;b|c && d"),
            Some(vec!["a;b|c".into(), "&&".into(), "d".into()])
        );
        assert_eq!(w(""), Some(vec![]));
        assert_eq!(w("'open"), None);
        assert_eq!(w("\"open"), None);
        assert_eq!(w("trailing\\"), None);
        assert_eq!(w("nul\0"), None);
    }

    #[cfg(windows)]
    #[test]
    fn windows_paths_keep_their_backslashes() {
        assert_eq!(
            split(r#""C:\Program Files\Tool\tool.exe" C:\x "say \"hi\"""#),
            Some(vec![
                r"C:\Program Files\Tool\tool.exe".into(),
                r"C:\x".into(),
                "say \"hi\"".into()
            ])
        );
    }

    #[test]
    fn environment_values_are_one_bounded_line() {
        let a = Account {
            id: "acc".into(),
            email: "me@example.com".into(),
            ..Account::new(crate::manage::model::Provider::Imap)
        };
        let m = Mail {
            subject: format!("Line one\r\nX-Injected: yes{}", "é".repeat(5000)),
            from: "ann@example.net".into(),
            ..Mail::default()
        };
        let env = environment(&a, &m, "incoming");
        let subject = &env.iter().find(|(k, _)| k == "PICACHO_SUBJECT").unwrap().1;
        assert!(!subject.contains(['\r', '\n']));
        assert!(subject.len() <= MAX_VALUE);
        assert!(
            env.iter()
                .any(|(k, v)| k == "PICACHO_DIRECTION" && v == "incoming")
        );
        assert!(
            env.iter()
                .any(|(k, v)| k == "PICACHO_FROM" && v == "ann@example.net")
        );
    }

    #[test]
    fn commands_are_allowed_on_this_computer_only_when_approved() {
        let p = crate::sys::temp_dir().join(format!("mail-test-{}", uuid::Uuid::new_v4()));
        let store = Store::open(&p).unwrap();
        assert!(!approved(&store, "notify-send hi"));
        approve(&store, ["notify-send hi"]);
        assert!(approved(&store, "notify-send hi"));
        assert!(approved(&store, "  notify-send hi "), "as trimmed");
        assert!(!approved(&store, "notify-send bye"));
        // A rule removed takes its allowance with it.
        forget_unused(&store, &[]);
        assert!(!approved(&store, "notify-send hi"));
        // Never shared with other computers.
        assert_eq!(
            crate::manage::backend::settings_sync::Group::of(APPROVED_PREFERENCE),
            None
        );
        drop(store);
        let _ = crate::sys::fs::remove_dir_all(p);
    }

    #[cfg(unix)]
    #[test]
    fn a_command_gets_the_message_and_is_stopped_when_too_long() -> Result<()> {
        let dir = crate::sys::temp_dir().join(format!("rule-command-{}", uuid::Uuid::new_v4()));
        crate::sys::fs::create_dir_all(&dir)?;
        let out = dir.join("out.txt");
        // The script reads its environment and input; the message's words
        // never reach the command line.
        let command = format!(
            "sh -c 'printf \"%s|\" \"$PICACHO_SUBJECT\" > \"$1\"; cat >> \"$1\"' sh '{}'",
            out.display()
        );
        let env = vec![(
            "PICACHO_SUBJECT".to_owned(),
            "$(touch pwned); hi".to_owned(),
        )];
        let mut job = Job::new(&command, env, Some(b"raw message".to_vec()))?;
        assert_eq!(run_for(&mut job, Duration::from_secs(10))?, Some(0));
        assert_eq!(
            crate::sys::fs::read_to_string(&out)?,
            "$(touch pwned); hi|raw message"
        );
        assert!(!std::path::Path::new("pwned").exists());
        // One that runs on is stopped.
        let mut slow = Job::new("sleep 30", Vec::new(), Some(vec![0; 1 << 20]))?;
        let started = web_time::Instant::now();
        assert!(run_for(&mut slow, Duration::from_millis(300)).is_err());
        assert!(started.elapsed() < Duration::from_secs(10));
        // One that isn't there says so.
        let mut missing = Job::new("/nonexistent/picacho-test-program", Vec::new(), None)?;
        assert!(run_for(&mut missing, Duration::from_secs(1)).is_err());
        let _ = crate::sys::fs::remove_dir_all(dir);
        Ok(())
    }
}
