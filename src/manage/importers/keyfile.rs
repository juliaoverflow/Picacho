//! The settings files of GNOME's and KDE's apps: GLib's key files
//! (Evolution's `.source` files) and KDE's configuration files (KMail's
//! identities and transports, Akonadi's resources, its mail filters).
//! Both are groups of `key=value` lines under `[Group]` headers, with `#`
//! (and in KDE's, `;`) comments and backslash escapes in values; KDE's
//! name nested groups `[Outer][Inner]` and mark keys with options in
//! brackets (`Path[$e]`, expanded from the environment), GLib's add a
//! locale to a key for its translations (`Name[de]`), which are left out.
use super::*;
use std::collections::HashMap;

/// The largest settings file read: KDE's filters and identities are a few
/// kilobytes.
pub(super) const MAX_FILE: u64 = 4 * 1024 * 1024;

/// A settings file's groups, each a map of its keys' values.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct KeyFile {
    groups: Vec<(String, HashMap<String, String>)>,
}

impl KeyFile {
    /// The file at `path`, `None` where it can't be read or is too large
    /// to be one.
    pub(super) fn read(path: &Path) -> Option<Self> {
        let meta = crate::sys::fs::metadata(path).ok()?;
        if !meta.is_file() || meta.len() > MAX_FILE {
            return None;
        }
        let bytes = crate::sys::fs::read(path).ok()?;
        Some(Self::parse(&String::from_utf8_lossy(&bytes)))
    }

    /// A settings file's text.
    pub(super) fn parse(text: &str) -> Self {
        let mut groups: Vec<(String, HashMap<String, String>)> = Vec::new();
        for line in text.lines() {
            let line = line.trim_start();
            if line.is_empty() || line.starts_with('#') || line.starts_with(';') {
                continue;
            }
            if line.starts_with('[') {
                let header = line.trim_end();
                if let Some(inner) = header.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
                    // KDE's nested groups, `[A][B]`, kept as written inside.
                    let name = inner.to_owned();
                    match groups.iter().position(|(g, _)| *g == name) {
                        // A group written twice adds to the first.
                        Some(at) => {
                            let group = groups.remove(at);
                            groups.push(group);
                        }
                        None => groups.push((name, HashMap::new())),
                    }
                }
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            let Some((_, group)) = groups.last_mut() else {
                continue;
            };
            let key = key.trim_end();
            let (key, expand) = match key.split_once('[') {
                Some((name, options)) => {
                    // `Name[de]`: a translation, left out; `Path[$e]` and
                    // `Key[$i]` are KDE's options.
                    if !options.starts_with('$') {
                        continue;
                    }
                    (name.trim_end(), options.contains('e'))
                }
                None => (key, false),
            };
            let mut value = unescape(value.trim());
            if expand {
                value = expand_env(&value);
            }
            group.insert(key.to_owned(), value);
        }
        Self { groups }
    }

    /// The value of `key` in `group`.
    pub(super) fn get(&self, group: &str, key: &str) -> Option<&str> {
        self.group(group)?.get(key).map(String::as_str)
    }

    /// The value of `key` in `group`, or empty.
    pub(super) fn text(&self, group: &str, key: &str) -> String {
        self.get(group, key).unwrap_or("").to_owned()
    }

    /// The value of `key` in `group` as a whole number.
    pub(super) fn number(&self, group: &str, key: &str) -> Option<i64> {
        self.get(group, key)?.trim().parse().ok()
    }

    /// The value of `key` in `group` as a yes or no (`true`/`false`, KDE's
    /// `1`/`0`, `yes`/`no`, `on`/`off`).
    pub(super) fn flag(&self, group: &str, key: &str) -> Option<bool> {
        match self.get(group, key)?.trim().to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" | "on" => Some(true),
            "false" | "0" | "no" | "off" => Some(false),
            _ => None,
        }
    }

    /// The keys and values of `group`.
    pub(super) fn group(&self, group: &str) -> Option<&HashMap<String, String>> {
        self.groups.iter().find(|(g, _)| g == group).map(|(_, m)| m)
    }

    /// The groups' names, in the file's order.
    pub(super) fn groups(&self) -> impl Iterator<Item = &str> {
        self.groups.iter().map(|(g, _)| g.as_str())
    }
}

/// A value's backslash escapes read: `\s` a space, `\n`, `\t`, `\r`, `\\`,
/// and KDE's `\xNN` bytes; others kept as written.
fn unescape(value: &str) -> String {
    let mut bytes: Vec<u8> = Vec::with_capacity(value.len());
    let mut chars = value.chars().peekable();
    let push = |c: char, bytes: &mut Vec<u8>| {
        let mut buf = [0u8; 4];
        bytes.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
    };
    while let Some(c) = chars.next() {
        if c != '\\' {
            push(c, &mut bytes);
            continue;
        }
        match chars.next() {
            Some('s') => bytes.push(b' '),
            Some('n') => bytes.push(b'\n'),
            Some('t') => bytes.push(b'\t'),
            Some('r') => bytes.push(b'\r'),
            Some('\\') => bytes.push(b'\\'),
            Some('x') => {
                let hex: String = (0..2)
                    .filter_map(|_| chars.next_if(char::is_ascii_hexdigit))
                    .collect();
                match u8::from_str_radix(&hex, 16) {
                    Ok(b) if hex.len() == 2 => bytes.push(b),
                    _ => {
                        bytes.extend_from_slice(b"\\x");
                        bytes.extend_from_slice(hex.as_bytes());
                    }
                }
            }
            Some(other) => {
                bytes.push(b'\\');
                push(other, &mut bytes);
            }
            None => bytes.push(b'\\'),
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// A path as KDE expands one (`[$e]`): `$HOME`, `${HOME}` and the XDG
/// folders' variables (from the environment, else their defaults), and a
/// leading `~`. Other variables are left as written: nothing else is
/// looked up, and nothing is run (KDE's `$(command)` isn't).
pub(super) fn expand_env(value: &str) -> String {
    let home = directories::BaseDirs::new()
        .map(|b| b.home_dir().to_string_lossy().into_owned())
        .unwrap_or_default();
    let var = |name: &str| -> Option<String> {
        let default = match name {
            "HOME" => return Some(home.clone()),
            "XDG_DATA_HOME" => ".local/share",
            "XDG_CONFIG_HOME" => ".config",
            "XDG_CACHE_HOME" => ".cache",
            _ => return None,
        };
        Some(
            std::env::var(name)
                .ok()
                .filter(|v| Path::new(v).is_absolute())
                .unwrap_or_else(|| format!("{home}/{default}")),
        )
    };
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    if let Some(after) = rest.strip_prefix('~')
        && (after.is_empty() || after.starts_with('/'))
    {
        out.push_str(&home);
        rest = after;
    }
    while let Some(at) = rest.find('$') {
        out.push_str(&rest[..at]);
        let after = &rest[at + 1..];
        let (name, used) = if let Some(braced) = after.strip_prefix('{') {
            match braced.find('}') {
                Some(end) => (&braced[..end], end + 2),
                None => ("", 0),
            }
        } else {
            let end = after
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .unwrap_or(after.len());
            (&after[..end], end)
        };
        match var(name) {
            Some(v) if used > 0 => {
                out.push_str(&v);
                rest = &after[used..];
            }
            _ => {
                out.push('$');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_files_are_read() {
        let file = KeyFile::parse(
            "# comment\n[Data Source]\nDisplayName=Ana\\sLima\nDisplayName[de]=Ana DE\n\n[Mail Account]\nBackendName = imapx\n\n[Filter #0]\nname=Lists\\nTwo\nPath[$e]=$HOME/mail\nRaw=a\\xc3\\xa9b\n[Data Source]\nEnabled=true\n",
        );
        assert_eq!(file.get("Data Source", "DisplayName"), Some("Ana Lima"));
        assert_eq!(file.flag("Data Source", "Enabled"), Some(true));
        assert_eq!(file.text("Mail Account", "BackendName"), "imapx");
        assert_eq!(file.text("Filter #0", "name"), "Lists\nTwo");
        assert_eq!(file.text("Filter #0", "Raw"), "aéb");
        assert!(file.text("Filter #0", "Path").ends_with("/mail"));
        assert!(!file.text("Filter #0", "Path").contains('$'));
        assert_eq!(file.get("Nowhere", "x"), None);
        assert_eq!(
            file.groups().collect::<Vec<_>>(),
            ["Mail Account", "Filter #0", "Data Source"]
        );
    }

    #[test]
    fn only_known_variables_are_expanded() {
        let home = directories::BaseDirs::new()
            .map(|b| b.home_dir().to_string_lossy().into_owned())
            .unwrap_or_default();
        assert_eq!(expand_env("~/x"), format!("{home}/x"));
        assert_eq!(expand_env("${HOME}/y"), format!("{home}/y"));
        assert_eq!(expand_env("$UNKNOWN/z"), "$UNKNOWN/z");
        assert_eq!(expand_env("$(rm -rf)"), "$(rm -rf)");
        assert_eq!(expand_env("~other"), "~other");
        assert_eq!(expand_env("a$"), "a$");
    }
}
