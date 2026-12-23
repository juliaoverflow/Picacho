//! The files a signature is of, or isn't. A container can have a thousand,
//! and hundreds of signatures: the names are kept once for all of them.
use std::sync::Arc;

#[derive(Clone, Default, PartialEq, Eq)]
pub struct FileNames {
    all: Arc<[String]>,
    /// Which of them, by their place.
    these: Arc<[u16]>,
}

impl FileNames {
    /// Those of `all` at `these`.
    pub(super) fn of(all: &Arc<[String]>, these: impl IntoIterator<Item = usize>) -> Self {
        Self {
            all: Arc::clone(all),
            these: these
                .into_iter()
                .filter_map(|i| u16::try_from(i).ok())
                .collect(),
        }
    }
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.these
            .iter()
            .filter_map(|i| self.all.get(usize::from(*i)))
            .map(String::as_str)
    }
    pub fn len(&self) -> usize {
        self.these.len()
    }
    pub fn is_empty(&self) -> bool {
        self.these.is_empty()
    }
}

impl<S: Into<String>> FromIterator<S> for FileNames {
    fn from_iter<I: IntoIterator<Item = S>>(names: I) -> Self {
        let all: Arc<[String]> = names.into_iter().map(Into::into).collect();
        Self::of(&all, 0..all.len())
    }
}

impl<S: AsRef<str>, const N: usize> PartialEq<[S; N]> for FileNames {
    fn eq(&self, other: &[S; N]) -> bool {
        self.iter().eq(other.iter().map(AsRef::as_ref))
    }
}

impl std::fmt::Debug for FileNames {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}
