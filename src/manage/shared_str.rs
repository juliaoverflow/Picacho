//! `SharedStr`: text many messages have the same of, kept once.
//!
//! A message list holds tens of thousands of `Mail`s, and every one of them
//! names its account and its server folder, nearly always one of a handful;
//! its sender, its sender's address and its recipients are mostly the same
//! few dozen people too. As `String`s each was an allocation of its own
//! (100,000 identical ones for the account and folder of 50,000 messages).
//! A `SharedStr` is a reference to one shared copy, found in a process-wide
//! pool as it is made: the same text, however many messages have it, is in
//! memory once, and a list read again (a mailbox reloaded) shares it with
//! the list it replaces rather than holding it twice meanwhile.
//!
//! It reads as a `str` (`Deref`), compares with `str` and `String` either
//! way round, and is written to JSON and read from it as a string, so the
//! cache's format is unchanged.
use std::borrow::{Borrow, Cow};
use std::collections::HashSet;
use std::fmt;
use std::hash::{Hash, Hasher};
use std::ops::Deref;
use std::sync::{Arc, LazyLock, Mutex};

/// Text kept once however many have it; see the module.
#[derive(Clone)]
pub struct SharedStr(Arc<str>);

/// The texts made, each once. Kept until no one else holds one: whenever
/// the pool has doubled since it was last swept, those only it holds go.
struct Pool {
    texts: HashSet<Arc<str>>,
    /// How many it held after the last sweep.
    swept: usize,
}

/// Longer text isn't looked for in the pool (nor put in it): a subject or a
/// whole address list is seldom the same twice, and hashing it would cost
/// more than it saves.
const MAX_POOLED: usize = 256;

static POOL: LazyLock<Mutex<Pool>> = LazyLock::new(|| {
    Mutex::new(Pool {
        texts: HashSet::new(),
        swept: 0,
    })
});

static EMPTY: LazyLock<Arc<str>> = LazyLock::new(|| Arc::from(""));

impl SharedStr {
    /// `text`, shared with every other `SharedStr` of the same text.
    pub fn new(text: &str) -> Self {
        if text.is_empty() {
            return Self(EMPTY.clone());
        }
        if text.len() > MAX_POOLED {
            return Self(Arc::from(text));
        }
        let mut pool = POOL.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(kept) = pool.texts.get(text) {
            return Self(kept.clone());
        }
        let kept: Arc<str> = Arc::from(text);
        pool.texts.insert(kept.clone());
        if pool.texts.len() >= (pool.swept * 2).max(1024) {
            pool.texts.retain(|t| Arc::strong_count(t) > 1);
            pool.swept = pool.texts.len();
        }
        Self(kept)
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Makes it empty.
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// The text as an `Arc`, shared (for GPUI's `SharedString`, which
    /// takes one without copying).
    pub fn to_arc(&self) -> Arc<str> {
        self.0.clone()
    }

    /// How many distinct texts the pool holds (tests).
    #[cfg(test)]
    fn pooled() -> usize {
        POOL.lock().unwrap_or_else(|e| e.into_inner()).texts.len()
    }

    /// Whether the pool holds `text` (tests).
    #[cfg(test)]
    fn is_pooled(text: &str) -> bool {
        POOL.lock()
            .unwrap_or_else(|e| e.into_inner())
            .texts
            .contains(text)
    }
}

impl Default for SharedStr {
    fn default() -> Self {
        Self(EMPTY.clone())
    }
}

impl Deref for SharedStr {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for SharedStr {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl AsRef<[u8]> for SharedStr {
    fn as_ref(&self) -> &[u8] {
        self.0.as_bytes()
    }
}

impl AsRef<std::ffi::OsStr> for SharedStr {
    fn as_ref(&self) -> &std::ffi::OsStr {
        self.0.as_ref().as_ref()
    }
}

impl AsRef<std::path::Path> for SharedStr {
    fn as_ref(&self) -> &std::path::Path {
        std::path::Path::new(&*self.0)
    }
}

impl Borrow<str> for SharedStr {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for SharedStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(&*self.0, f)
    }
}

impl fmt::Debug for SharedStr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Debug::fmt(&*self.0, f)
    }
}

impl PartialEq for SharedStr {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0 == other.0
    }
}
impl Eq for SharedStr {}

impl Hash for SharedStr {
    fn hash<H: Hasher>(&self, state: &mut H) {
        // As a `str` hashes, so that `Borrow<str>` lookups find it.
        (*self.0).hash(state)
    }
}

impl PartialOrd for SharedStr {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl Ord for SharedStr {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        (*self.0).cmp(&*other.0)
    }
}

macro_rules! eq_with {
    ($($t:ty),*) => {$(
        impl PartialEq<$t> for SharedStr {
            fn eq(&self, other: &$t) -> bool {
                *self.0 == **other
            }
        }
        impl PartialEq<SharedStr> for $t {
            fn eq(&self, other: &SharedStr) -> bool {
                **self == *other.0
            }
        }
    )*};
}
eq_with!(String, &str, &String, Box<str>, Cow<'_, str>);

impl PartialEq<str> for SharedStr {
    fn eq(&self, other: &str) -> bool {
        *self.0 == *other
    }
}
impl PartialEq<SharedStr> for str {
    fn eq(&self, other: &SharedStr) -> bool {
        *self == *other.0
    }
}

impl PartialOrd<str> for SharedStr {
    fn partial_cmp(&self, other: &str) -> Option<std::cmp::Ordering> {
        Some((*self.0).cmp(other))
    }
}

impl From<&str> for SharedStr {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}
impl From<&mut str> for SharedStr {
    fn from(text: &mut str) -> Self {
        Self::new(text)
    }
}
impl From<String> for SharedStr {
    fn from(text: String) -> Self {
        Self::new(&text)
    }
}
impl From<&String> for SharedStr {
    fn from(text: &String) -> Self {
        Self::new(text)
    }
}
impl From<Box<str>> for SharedStr {
    fn from(text: Box<str>) -> Self {
        Self::new(&text)
    }
}
impl From<Cow<'_, str>> for SharedStr {
    fn from(text: Cow<'_, str>) -> Self {
        Self::new(&text)
    }
}
impl From<&SharedStr> for SharedStr {
    fn from(text: &SharedStr) -> Self {
        text.clone()
    }
}
impl From<SharedStr> for String {
    fn from(text: SharedStr) -> Self {
        text.0.to_string()
    }
}
impl From<&SharedStr> for String {
    fn from(text: &SharedStr) -> Self {
        text.0.to_string()
    }
}
impl From<SharedStr> for Arc<str> {
    fn from(text: SharedStr) -> Self {
        text.0
    }
}
impl From<SharedStr> for Box<str> {
    fn from(text: SharedStr) -> Self {
        Box::from(&*text.0)
    }
}
impl std::str::FromStr for SharedStr {
    type Err = std::convert::Infallible;
    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(Self::new(text))
    }
}

impl serde::Serialize for SharedStr {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.0)
    }
}

impl<'de> serde::Deserialize<'de> for SharedStr {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl serde::de::Visitor<'_> for Visitor {
            type Value = SharedStr;
            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a string")
            }
            fn visit_str<E: serde::de::Error>(self, text: &str) -> Result<SharedStr, E> {
                Ok(SharedStr::new(text))
            }
        }
        d.deserialize_str(Visitor)
    }
}

impl rusqlite::ToSql for SharedStr {
    fn to_sql(&self) -> rusqlite::Result<rusqlite::types::ToSqlOutput<'_>> {
        Ok(rusqlite::types::ToSqlOutput::Borrowed(
            rusqlite::types::ValueRef::Text(self.0.as_bytes()),
        ))
    }
}

impl rusqlite::types::FromSql for SharedStr {
    fn column_result(value: rusqlite::types::ValueRef<'_>) -> rusqlite::types::FromSqlResult<Self> {
        value.as_str().map(SharedStr::new)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::prelude::v1::test;

    /// The same text is one copy, however it's made; it reads, compares,
    /// hashes and is written as the text; and copies no one holds leave
    /// the pool as it grows.
    #[test]
    fn same_text_is_kept_once() {
        let a = SharedStr::from("shared-str-test@example.com");
        let b = SharedStr::from(String::from("shared-str-test@example.com"));
        let c: SharedStr = serde_json::from_str("\"shared-str-test@example.com\"").unwrap();
        assert!(Arc::ptr_eq(&a.0, &b.0) && Arc::ptr_eq(&a.0, &c.0));
        assert_eq!(a, "shared-str-test@example.com");
        assert_eq!("shared-str-test@example.com", a);
        assert_eq!(a, String::from("shared-str-test@example.com"));
        assert!(a.ends_with("example.com"));
        assert_eq!(
            serde_json::to_string(&a).unwrap(),
            "\"shared-str-test@example.com\""
        );
        let mut set = HashSet::new();
        set.insert(a.clone());
        assert!(set.contains("shared-str-test@example.com"));
        assert!(Arc::ptr_eq(&SharedStr::default().0, &SharedStr::from("").0));
        // Long text is its own.
        let long = "x".repeat(MAX_POOLED + 1);
        assert!(!Arc::ptr_eq(
            &SharedStr::new(&long).0,
            &SharedStr::new(&long).0
        ));

        drop((b, c));
        // Enough that the pool doubles, whatever other tests running at the
        // same time hold in it: then it's swept at least once.
        let n = (SharedStr::pooled() * 2 + 1).max(5000);
        for i in 0..n {
            drop(SharedStr::new(&format!("shared-str-test-{i}")));
        }
        let left = (0..n)
            .filter(|i| SharedStr::is_pooled(&format!("shared-str-test-{i}")))
            .count();
        assert!(left < n, "swept");
        // Still held: still the one copy.
        assert!(Arc::ptr_eq(
            &a.0,
            &SharedStr::new("shared-str-test@example.com").0
        ));
    }
}
