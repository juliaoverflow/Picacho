//! The font emoji are drawn in, in the interface and in mail (a theme's
//! `font.emoji`): Sillymoji, Pinal's own set, unless the theme names
//! another. Sillymoji is downloaded once, from its GitHub release; until
//! it's here, or when it can't be, emoji are the system's.
use crate::manage::store::Store;
use anyhow::{Context, Result, ensure};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicU64;

/// What a theme names for the system's emoji.
pub const SYSTEM: &str = "system";

/// Where Sillymoji's releases are. Each has the files its `dist/fonts` has.
const RELEASES_URL: &str = "https://github.com/pinaltech/Sillymoji/releases/download";

/// A font Picacho downloads.
///
/// To take a new release: set `version`, `sha256` and `size` to the
/// released file's, and `local` to false.
#[derive(Debug, PartialEq, Eq)]
pub struct EmojiFont {
    /// What themes and the theme editor call it.
    pub name: &'static str,
    /// Names its file here.
    id: &'static str,
    file: &'static str,
    version: &'static str,
    /// Not released yet: read from `local_dir` where it is, rather than
    /// downloaded, and not held to `sha256`, which each build changes.
    local: bool,
    sha256: &'static str,
    pub size: u64,
}

/// Unicode's own emoji, and nothing a text font would draw.
pub const SILLYMOJI: EmojiFont = EmojiFont {
    name: "Sillymoji",
    id: "sillymoji",
    file: "Sillymoji-COLRv1.ttf",
    version: "0.1.0",
    local: true,
    sha256: "a4cfd235d0f96a137ba07b14b0f5efb90ec9741bc0392f86a128ce0f20abee8a",
    size: 5_462_228,
};

/// `SILLYMOJI` and characters that have no emoji: chess pieces, playing
/// cards, runes, regions' flags and more.
pub const SILLYMOJI_EXTENDED: EmojiFont = EmojiFont {
    name: "Sillymoji Extended",
    id: "sillymoji-extended",
    file: "Sillymoji-Extended-COLRv1.ttf",
    version: "0.1.0",
    local: true,
    sha256: "a1889bcefa9d5782e34c873709e0359f35ddd0c5e3083489a42fc7e79342adda",
    size: 11_769_968,
};

/// What emoji are drawn in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Choice {
    Ours(&'static EmojiFont),
    /// Whatever the system draws them in.
    System,
    /// An installed font, by its family's name.
    Installed(String),
}

impl Default for Choice {
    fn default() -> Self {
        Self::Ours(&SILLYMOJI)
    }
}

impl Choice {
    /// The font a theme names, in any case; Sillymoji when it names none.
    pub fn named(name: Option<&str>) -> Self {
        let Some(name) = name.map(str::trim) else {
            return Self::default();
        };
        if name.eq_ignore_ascii_case(SYSTEM) {
            return Self::System;
        }
        [&SILLYMOJI, &SILLYMOJI_EXTENDED]
            .into_iter()
            .find(|font| font.name.eq_ignore_ascii_case(name))
            .map_or_else(|| Self::Installed(name.to_owned()), Self::Ours)
    }
}

/// Where a font not released yet is: `PICACHO_LOCAL_FONTS` (Settings →
/// Developer → Config, or the environment), or else what Sillymoji's
/// checkout beside Picacho's built.
fn local_dir() -> PathBuf {
    match crate::sync::app_config::get("PICACHO_LOCAL_FONTS") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../Sillymoji/dist/fonts"),
    }
}

impl EmojiFont {
    fn url(&self) -> String {
        format!("{RELEASES_URL}/v{}/{}", self.version, self.file)
    }

    fn installed_name(&self) -> String {
        format!("{}-{}.ttf", self.id, self.version)
    }

    /// The font's file, downloaded first if it isn't here. `received`
    /// counts the bytes as they arrive. Blocks; run off the main thread.
    pub fn read(&self, store: &Store, received: &AtomicU64) -> Result<Vec<u8>> {
        let dir = crate::manage::paths::fonts_dir_for(&store.path);
        self.read_from(&local_dir(), &dir, |to| {
            crate::sync::models::download_to(&self.url(), self.size, to, received)
        })
    }

    fn read_from(
        &self,
        local: &Path,
        dir: &Path,
        download: impl FnOnce(&Path) -> Result<(u64, [u8; 32])>,
    ) -> Result<Vec<u8>> {
        if self.local {
            let path = local.join(self.file);
            return crate::sys::fs::read(&path).with_context(|| path.display().to_string());
        }
        let path = dir.join(self.installed_name());
        if let Ok(bytes) = crate::sys::fs::read(&path)
            && bytes.len() as u64 == self.size
        {
            return Ok(bytes);
        }
        crate::sys::fs::create_dir_all(dir)?;
        let partial = dir.join(format!("{}.partial", self.installed_name()));
        let installed = download(&partial).and_then(|(size, digest)| {
            let digest: String = digest.iter().map(|b| format!("{b:02x}")).collect();
            ensure!(
                size == self.size && digest == self.sha256,
                "{} isn't the released file",
                self.file
            );
            crate::sys::fs::rename(&partial, &path)?;
            Ok(crate::sys::fs::read(&path)?)
        });
        if installed.is_err() {
            let _ = crate::sys::fs::remove_file(&partial);
        } else {
            self.remove_older(dir);
        }
        installed
    }

    /// Deletes this font's earlier versions.
    fn remove_older(&self, dir: &Path) {
        let Ok(entries) = crate::sys::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let version = name
                .strip_prefix(self.id)
                .and_then(|rest| rest.strip_prefix('-'))
                .is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()));
            if version && name != self.installed_name() {
                let _ = crate::sys::fs::remove_file(entry.path());
            }
        }
    }
}

#[cfg(test)]
#[path = "emoji_fonts_tests.rs"]
mod tests;
