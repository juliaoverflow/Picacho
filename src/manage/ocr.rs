//! Optional local OCR, for the full-text index: the text of attachments
//! that are pictures, and of PDFs that are scans (`attachment_text`), read
//! by Tesseract on this computer. Off by default (Settings → Local AI →
//! Text in pictures), and offered where Tesseract is installed; nothing is
//! downloaded and nothing leaves the computer.
//!
//! Tesseract (C++, with Leptonica's image readers) never sees a file from
//! mail: pictures are decoded by Picacho (the `image` crate, within
//! limits) and handed over as plain grayscale PGM on its input, its text
//! read from its output. It runs without a shell, with one thread, a
//! time limit, and its output bounded.
use crate::manage::store::Store;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use web_time::Instant;

/// Preference: pictures and scanned PDFs are read ("true"; off otherwise).
pub const PREFERENCE: &str = "attachment_ocr";

/// Environment: the Tesseract program to use (an absolute path), and the
/// languages it reads in (`eng+deu`), instead of those found.
pub const PROGRAM_VARIABLE: &str = "PICACHO_TESSERACT";
pub const LANGUAGES_VARIABLE: &str = "PICACHO_TESSERACT_LANGS";

/// Whether this platform can run Tesseract (desktops; phones have none to
/// run).
pub const SUPPORTED: bool = !cfg!(any(target_os = "android", target_os = "ios"));

/// The most text taken from one picture.
const MAX_OUTPUT: u64 = 256 << 10;
/// How long finding Tesseract may take (each of its two runs).
const PROBE_TIMEOUT: Duration = Duration::from_secs(10);
/// The most languages read at once: each one slows reading down.
const MAX_LANGUAGES: usize = 3;

static ON: AtomicBool = AtomicBool::new(false);
static ENGINE: OnceLock<Option<Engine>> = OnceLock::new();

/// Whether OCR is on (and Tesseract was found): pictures' text is in the
/// index, so a search of attachments' words may find them.
pub fn is_on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Notes whether OCR is on, as the preference says.
pub fn set_on(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

/// Whether `store`'s preference has OCR on.
pub fn wanted(store: &Store) -> bool {
    SUPPORTED && store.preference(PREFERENCE).as_deref() == Some("true")
}

/// Tesseract, where OCR is on for `store` and it is installed. Looks for
/// it the first time (running it twice): not on the interface's thread.
pub fn for_store(store: &Store) -> Option<&'static Engine> {
    let wanted = wanted(store);
    let engine = if wanted { engine() } else { None };
    set_on(engine.is_some());
    engine
}

/// Tesseract, found once a process (None where it isn't installed). Runs
/// it: not on the interface's thread.
pub fn engine() -> Option<&'static Engine> {
    ENGINE.get_or_init(find).as_ref()
}

/// Tesseract as found, without looking: None while it hasn't been looked
/// for yet (`engine` looks).
pub fn found() -> Option<Option<&'static Engine>> {
    ENGINE.get().map(Option::as_ref)
}

/// Tesseract, found.
#[derive(Debug)]
pub struct Engine {
    program: PathBuf,
    /// Its version, as it says (`5.3.4`).
    pub version: String,
    /// The languages read, Tesseract's names joined by `+` (`eng+deu`).
    pub languages: String,
}

impl Engine {
    /// The text in `image` (8-bit grayscale, `width` by `height`), read
    /// within `timeout`; None where Tesseract failed or took too long.
    pub fn read(&self, image: &[u8], width: u32, height: u32, timeout: Duration) -> Option<String> {
        if image.len() as u64 != u64::from(width) * u64::from(height) || width == 0 || height == 0 {
            return None;
        }
        let mut pgm = format!("P5\n{width} {height}\n255\n").into_bytes();
        pgm.extend_from_slice(image);
        let out = run(
            &self.program,
            &["stdin", "stdout", "-l", &self.languages, "--psm", "3"],
            Some(pgm),
            timeout,
        )?;
        let text = String::from_utf8_lossy(&out).replace('\u{0C}', "\n");
        Some(text.trim().to_owned())
    }
}

/// Runs `program` with `args`, `input` on its input; its output (up to
/// `MAX_OUTPUT`), if it ended well within `timeout`.
fn run(
    program: &Path,
    args: &[&str],
    input: Option<Vec<u8>>,
    timeout: Duration,
) -> Option<Vec<u8>> {
    let mut command = Command::new(program);
    command
        .args(args)
        // One thread: indexing goes on in the background, beside
        // everything else.
        .env("OMP_THREAD_LIMIT", "1")
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt as _;
        // No console window flashing up.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command.spawn().ok()?;
    // Fed and read from threads of their own: a program that stops reading
    // (or writing) mustn't hold this one up. Killed, its pipes close and
    // both end.
    let writer = match (child.stdin.take(), input) {
        (Some(mut stdin), Some(input)) => Some(crate::sys::thread::spawn(move || {
            let _ = stdin.write_all(&input);
        })),
        _ => None,
    };
    let reader = child.stdout.take().map(|stdout| {
        crate::sys::thread::spawn(move || {
            let mut out = Vec::new();
            let _ = stdout.take(MAX_OUTPUT).read_to_end(&mut out);
            out
        })
    });
    let deadline = Instant::now() + timeout;
    let ok = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.success(),
            Ok(None) if Instant::now() < deadline => {
                crate::sys::thread::sleep(Duration::from_millis(20))
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break false;
            }
        }
    };
    if let Some(w) = writer {
        let _ = w.join();
    }
    let out = reader.and_then(|r| r.join().ok()).unwrap_or_default();
    ok.then_some(out)
}

/// Looks for Tesseract: `PICACHO_TESSERACT`, else on the `PATH` (its
/// absolute folders only), else where its installers put it.
fn find() -> Option<Engine> {
    if !SUPPORTED {
        return None;
    }
    let program = program()?;
    let version = run(&program, &["--version"], None, PROBE_TIMEOUT)?;
    let version = String::from_utf8_lossy(&version);
    let version = version
        .lines()
        .next()?
        .trim()
        .strip_prefix("tesseract")?
        .trim()
        .trim_start_matches('v')
        .chars()
        .take(32)
        .collect::<String>();
    let listed = run(&program, &["--list-langs"], None, PROBE_TIMEOUT)?;
    let installed = installed_languages(&String::from_utf8_lossy(&listed));
    let languages = std::env::var(LANGUAGES_VARIABLE)
        .ok()
        .and_then(|v| chosen_languages(&v, &installed))
        .or_else(|| {
            let mut wanted = vec![crate::i18n::language().to_owned()];
            wanted.extend(sys_locale::get_locales());
            pick_languages(&wanted, &installed)
        })?;
    Some(Engine {
        program,
        version,
        languages,
    })
}

fn program() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os(PROGRAM_VARIABLE) {
        let path = PathBuf::from(path);
        // Only an absolute path: a bare name would be looked for in the
        // current folder on some systems.
        return (path.is_absolute() && path.is_file()).then_some(path);
    }
    let name = if cfg!(windows) {
        "tesseract.exe"
    } else {
        "tesseract"
    };
    let on_path = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .unwrap_or_default()
        .into_iter()
        // A relative folder on the PATH (".", or an empty entry) is the
        // current folder's: never run a program from there.
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(name))
        .find(|p| p.is_file());
    on_path.or_else(|| {
        let mut known: Vec<PathBuf> = Vec::new();
        if cfg!(windows) {
            for var in ["ProgramFiles", "ProgramFiles(x86)", "LOCALAPPDATA"] {
                if let Some(base) = std::env::var_os(var) {
                    let base = PathBuf::from(base);
                    known.push(base.join("Tesseract-OCR").join(name));
                    known.push(base.join("Programs").join("Tesseract-OCR").join(name));
                }
            }
        } else {
            for dir in [
                "/opt/homebrew/bin",
                "/usr/local/bin",
                "/opt/local/bin",
                "/usr/bin",
            ] {
                known.push(Path::new(dir).join(name));
            }
        }
        known.into_iter().find(|p| p.is_absolute() && p.is_file())
    })
}

/// A language name Tesseract could have: letters, digits, `_` and `-`.
fn language_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 32
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

/// The languages `--list-langs` lists, without its heading and those that
/// aren't languages (orientation, equations).
fn installed_languages(listed: &str) -> Vec<String> {
    listed
        .lines()
        .map(str::trim)
        .filter(|l| language_name(l) && !matches!(*l, "osd" | "equ"))
        .take(512)
        .map(str::to_owned)
        .collect()
}

/// `PICACHO_TESSERACT_LANGS`' languages, those installed.
fn chosen_languages(value: &str, installed: &[String]) -> Option<String> {
    let chosen: Vec<&str> = value
        .split(['+', ',', ' '])
        .map(str::trim)
        .filter(|l| language_name(l) && installed.iter().any(|i| i == l))
        .take(MAX_LANGUAGES * 2)
        .collect();
    (!chosen.is_empty()).then(|| chosen.join("+"))
}

/// The installed languages for the interface's and the system's languages
/// (BCP 47 tags), and English, at most `MAX_LANGUAGES`; else the first
/// installed.
fn pick_languages(wanted: &[String], installed: &[String]) -> Option<String> {
    let mut picked: Vec<&str> = Vec::new();
    let tags = wanted
        .iter()
        .map(String::as_str)
        .chain(std::iter::once("en"));
    for tag in tags {
        let Some(code) = tesseract_language(tag) else {
            continue;
        };
        if installed.iter().any(|i| i == code) && !picked.contains(&code) {
            picked.push(code);
        }
        if picked.len() >= MAX_LANGUAGES {
            break;
        }
    }
    if picked.is_empty() {
        return installed.first().cloned();
    }
    Some(picked.join("+"))
}

/// Tesseract's name for the language of BCP 47 tag `tag`.
fn tesseract_language(tag: &str) -> Option<&'static str> {
    let tag = tag.replace('_', "-").to_ascii_lowercase();
    let mut parts = tag.split('-');
    let lang = parts.next()?;
    let rest: Vec<&str> = parts.collect();
    Some(match lang {
        "zh" => {
            if rest
                .iter()
                .any(|p| matches!(*p, "hant" | "tw" | "hk" | "mo"))
            {
                "chi_tra"
            } else {
                "chi_sim"
            }
        }
        "en" => "eng",
        "es" => "spa",
        "de" => "deu",
        "fr" => "fra",
        "it" => "ita",
        "pt" => "por",
        "nl" => "nld",
        "sv" => "swe",
        "da" => "dan",
        "nb" | "no" | "nn" => "nor",
        "fi" => "fin",
        "pl" => "pol",
        "cs" => "ces",
        "sk" => "slk",
        "hu" => "hun",
        "ro" => "ron",
        "ru" => "rus",
        "uk" => "ukr",
        "be" => "bel",
        "bg" => "bul",
        "el" => "ell",
        "tr" => "tur",
        "he" | "iw" => "heb",
        "ar" => "ara",
        "fa" => "fas",
        "ur" => "urd",
        "hi" => "hin",
        "bn" => "ben",
        "ta" => "tam",
        "ja" => "jpn",
        "ko" => "kor",
        "vi" => "vie",
        "th" => "tha",
        "id" | "in" => "ind",
        "ms" => "msa",
        "ca" => "cat",
        "eu" => "eus",
        "gl" => "glg",
        "hr" => "hrv",
        "sr" => "srp",
        "sl" => "slv",
        "et" => "est",
        "lv" => "lav",
        "lt" => "lit",
        "af" => "afr",
        "is" => "isl",
        "ga" => "gle",
        "cy" => "cym",
        "sq" => "sqi",
        "mk" => "mkd",
        "ka" => "kat",
        "hy" => "hye",
        "az" => "aze",
        "kk" => "kaz",
        "uz" => "uzb",
        "fil" | "tl" => "fil",
        "sw" => "swa",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages_are_picked_from_those_installed() {
        let installed = installed_languages(
            "List of available languages in \"/usr/share/tessdata/\" (4):\nafr\ndeu\neng\nosd\nchi_tra\n../evil\n",
        );
        assert_eq!(installed, ["afr", "deu", "eng", "chi_tra"]);
        let tags = |t: &[&str]| t.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            pick_languages(&tags(&["de-AT", "fr-FR"]), &installed).as_deref(),
            Some("deu+eng")
        );
        assert_eq!(
            pick_languages(&tags(&["zh-Hant-TW"]), &installed).as_deref(),
            Some("chi_tra+eng")
        );
        // Nothing wanted is installed: the first that is.
        let only = vec!["afr".to_owned()];
        assert_eq!(
            pick_languages(&tags(&["ja"]), &only).as_deref(),
            Some("afr")
        );
        assert_eq!(pick_languages(&tags(&["ja"]), &[]), None);
        assert_eq!(
            chosen_languages("eng+deu;rm -rf+jpn", &installed).as_deref(),
            Some("eng")
        );
        assert_eq!(
            chosen_languages("deu, eng", &installed).as_deref(),
            Some("deu+eng")
        );
    }

    /// Reads a picture of text where Tesseract is installed (skipped where
    /// it isn't).
    #[test]
    fn reads_a_picture_where_tesseract_is_installed() {
        let Some(engine) = engine() else {
            return;
        };
        assert!(!engine.languages.is_empty() && !engine.version.is_empty());
        // Bad dimensions are refused before anything runs.
        assert_eq!(engine.read(&[0; 10], 4, 4, Duration::from_secs(5)), None);
        let Some((w, h, pixels)) = crate::manage::attachment_text::tests::text_picture("HELLO")
        else {
            return;
        };
        let text = engine
            .read(&pixels, w, h, Duration::from_secs(60))
            .unwrap_or_default();
        assert!(text.to_uppercase().contains("HELLO"), "{text:?}");
    }
}
