//! The backend's side of multilingual mail (RFC 8255, read in
//! `sync::mime::multilingual`): which language a message is read in where
//! the reader chose one (`chosen_language`, kept per message like its text
//! encoding), and reading kept mail again when the person's languages
//! change, so lists show each message's subject and preview in the
//! language it now opens in (`follow_reading_languages`).
use super::*;
use crate::manage::reading::language_key;

/// The preference holding the languages multilingual mail kept here was
/// last read for (`i18n::reading_languages`, joined).
const READ_FOR: &str = "multilingual-read-for";
/// The most messages read again at once when the languages change: each
/// is parsed from its source, in the background.
const MOST_READ_AGAIN: usize = 2_000;

impl Backend {
    /// The language chosen for `m` in the reader, as its place in
    /// `Mail::languages`, where one was.
    pub fn chosen_language(&self, m: &Mail) -> Option<usize> {
        self.store
            .preference(&language_key(&m.account, &m.id))
            .and_then(|v| v.trim().parse().ok())
    }

    /// Chooses the language `m` is read in (`None`: the person's own), and
    /// reads it again in that language.
    pub fn choose_language(&self, a: &Account, m: &Mail, version: Option<usize>) -> Result<Mail> {
        let key = language_key(&m.account, &m.id);
        // Too large to keep: its text came from its parts, and there's no
        // source to read again.
        if !self.store.has_raw(&m.id)? {
            self.read(a, m)?;
            ensure!(
                self.store.has_raw(&m.id)?,
                t!("reading-choices-this-message-is-too-large")
            );
        }
        match version {
            Some(v) => {
                ensure!(
                    v < m.languages().len().max(1),
                    t!("manage-backend-attachment-not-found")
                );
                self.store.set_preference(&key, &v.to_string())?;
            }
            None => self.store.remove_preference(&key)?,
        }
        self.read(a, m)
    }

    /// How `m` is read as the reader chose: its text encoding and language.
    pub fn read_as(&self, m: &Mail) -> crate::sync::mime::ReadAs {
        crate::sync::mime::ReadAs {
            charset: self.chosen_charset(m),
            language: self.chosen_language(m),
            typed: false,
        }
    }

    /// Reads multilingual mail kept here again where the person's
    /// languages changed since it was read (Settings' language, the
    /// system's), so its row is in the language it opens in. Messages read
    /// in a language chosen for them are left as they are. The ids read
    /// again; none where the languages are as they were.
    pub fn follow_reading_languages(&self) -> Result<Vec<String>> {
        let now = crate::i18n::reading_languages().join(",");
        if self.store.preference(READ_FOR).as_deref() == Some(now.as_str()) {
            return Ok(Vec::new());
        }
        let mut read = Vec::new();
        for a in self.store.accounts()? {
            let ids = self.store.downloaded_ids(&a.id, "")?;
            let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
            // Only rows that list languages are parsed.
            let rows = self
                .store
                .rows_by_ids_where(&ids, &|_, data| data.contains("\"languages\":["))?;
            for row in rows {
                if read.len() >= MOST_READ_AGAIN {
                    break;
                }
                let m = row.into_mail();
                if self.chosen_language(&m).is_some() {
                    continue;
                }
                match self.read(&a, &m) {
                    Ok(_) => read.push(m.id.clone()),
                    Err(e) => eprintln!("Picacho: couldn't read {} again: {e:#}", m.id),
                }
            }
        }
        self.store.set_preference(READ_FOR, &now)?;
        Ok(read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Removes its folder when dropped.
    struct Dir(std::path::PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = crate::sys::fs::remove_dir_all(&self.0);
        }
    }

    /// A backend on a store of its own, with a POP3 account kept on it.
    fn backend() -> Result<(Backend, Account, Dir)> {
        let dir = Dir(crate::sys::temp_dir().join(format!(
            "picacho-multilingual-{}",
            uuid::Uuid::new_v4().simple()
        )));
        let keys: std::sync::Arc<crate::manage::vault::MemoryKeys> = std::sync::Arc::default();
        let store = crate::manage::store::Store::open_with_keys(&dir.0, keys)?;
        let b = Backend::new(std::sync::Arc::new(store));
        let mut a = Account::new(Provider::Pop3);
        a.email = "ana@example.org".into();
        b.store.save_account(&a)?;
        Ok((b, a, dir))
    }

    const MESSAGE: &[u8] = b"From: a@example.com\r\nSubject: Top\r\nMessage-ID: <m@example.com>\r\n\
        Content-Type: multipart/multilingual; boundary=b\r\n\r\n\
        --b\r\nContent-Type: text/plain\r\n\r\nPreface\r\n\
        --b\r\nContent-Type: message/rfc822\r\nContent-Language: en\r\n\r\nSubject: Hello\r\n\r\nHello\r\n\
        --b\r\nContent-Type: message/rfc822\r\nContent-Language: de\r\n\r\nSubject: Hallo\r\n\r\nHallo\r\n\
        --b--\r\n";

    /// A language chosen for a message is kept and read in; choosing none
    /// goes back to the person's own.
    #[test]
    fn a_chosen_language_is_read_in_and_kept() -> Result<()> {
        let (b, a, _dir) = backend()?;
        let mut m = Mail {
            id: format!("{}:INBOX:1:1", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Inbox,
            remote_folder: "INBOX".into(),
            uid: 1,
            ..Mail::default()
        };
        b.store.save_download(&m, MESSAGE)?;
        let read = b.read(&a, &m)?;
        assert_eq!(read.subject, "Hello");
        m = read;
        let german = b.choose_language(&a, &m, Some(1))?;
        assert_eq!(german.subject, "Hallo");
        assert_eq!(german.body.as_deref(), Some("Hallo"));
        assert_eq!(b.chosen_language(&m), Some(1));
        // Opened again later, it stays in German.
        assert_eq!(b.read(&a, &m)?.subject, "Hallo");
        let back = b.choose_language(&a, &m, None)?;
        assert_eq!(back.subject, "Hello");
        assert_eq!(b.chosen_language(&m), None);
        Ok(())
    }

    /// Kept mail is read again when the languages change, once.
    #[test]
    fn kept_mail_follows_the_reading_languages() -> Result<()> {
        let (b, a, _dir) = backend()?;
        let mut m = Mail {
            id: format!("{}:INBOX:1:1", a.id),
            account: a.id.as_str().into(),
            folder: Folder::Inbox,
            remote_folder: "INBOX".into(),
            uid: 1,
            ..Mail::default()
        };
        // Kept as read for other languages.
        m.subject = "Hallo".into();
        m.set_languages(vec![LanguageVersion {
            tag: "de".into(),
            shown: true,
            ..LanguageVersion::default()
        }]);
        b.store.save_download(&m, MESSAGE)?;
        b.store.set_preference(READ_FOR, "de")?;
        assert_eq!(b.follow_reading_languages()?, [m.id.clone()]);
        assert_eq!(b.store.message(&m.id)?.unwrap().subject, "Hello");
        assert!(b.follow_reading_languages()?.is_empty());
        Ok(())
    }

    /// Read ahead without its attachments, a multilingual message (as JMAP
    /// describes it) is read whole instead.
    #[test]
    fn multilingual_mail_read_ahead_is_read_whole() {
        let listed = Mail::default();
        let mut next = Mail {
            body: Some("This message comes in several languages.".to_owned()).into(),
            ..Mail::default()
        };
        assert!(super::super::text_only_row(&listed, next.clone()).is_some());
        next.set_languages(vec![LanguageVersion {
            tag: "en".into(),
            ..LanguageVersion::default()
        }]);
        assert!(super::super::text_only_row(&listed, next).is_none());
    }
}
