//! Files on a JMAP server (draft-ietf-jmap-filenode): where the session
//! has an account with the FileNode capability, an attachment can be kept
//! there, in a "Mail Attachments" directory (inside the directory with the
//! `documents` role where there's one, else at the top, else inside the
//! one with the `root` or `home` role), named as it was and renamed by the
//! server where the name is taken (`onExists: rename`, §3.4).
use super::*;

/// The FileNode capability (draft-ietf-jmap-filenode §2.1).
pub const FILENODE: &str = "urn:ietf:params:jmap:filenode";
/// The directory attachments are kept in.
pub const ATTACHMENTS_DIRECTORY: &str = "Mail Attachments";
/// The most of a file's name kept, in bytes, where the server doesn't say
/// (§2.1: `maxSizeFileNodeName` is at least 100).
const MIN_NAME: usize = 100;
/// The most read of a server's `forbiddenNameChars`.
const MAX_FORBIDDEN: usize = 256;

/// An account with files, as its capability describes it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileAccount {
    pub account: String,
    /// Where a node is seen on the web (§2.1 `webUrlTemplate`, `{id}`).
    pub web_url_template: Option<String>,
    pub may_create_top_level: bool,
    pub max_name: usize,
    pub forbidden: String,
}

impl FileAccount {
    /// The sign-in's account with files: the one the session names for
    /// the capability, else the mail account where it has it.
    pub(super) fn read(v: &Value, mail_account: &str) -> Option<Self> {
        v["capabilities"].get(FILENODE)?;
        let account = v["primaryAccounts"][FILENODE]
            .as_str()
            .filter(|a| !a.is_empty())
            .or_else(|| {
                v["accounts"][mail_account]["accountCapabilities"]
                    .get(FILENODE)
                    .map(|_| mail_account)
            })?;
        let caps = &v["accounts"][account]["accountCapabilities"][FILENODE];
        if caps.is_null() {
            return None;
        }
        Some(Self {
            account: account.to_owned(),
            web_url_template: caps["webUrlTemplate"]
                .as_str()
                .filter(|t| t.starts_with("https://") && t.len() <= 2048)
                .map(str::to_owned),
            may_create_top_level: caps["mayCreateTopLevelFileNode"].as_bool().unwrap_or(false),
            max_name: caps["maxSizeFileNodeName"]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok())
                .unwrap_or(MIN_NAME)
                .clamp(MIN_NAME, 4096),
            forbidden: caps["forbiddenNameChars"]
                .as_str()
                .unwrap_or_default()
                .chars()
                .take(MAX_FORBIDDEN)
                .collect(),
        })
    }

    /// `name` as the server takes it (§3.1.1): Normalization Form C,
    /// without `/`, control characters or the server's forbidden ones,
    /// neither `.` nor `..`, within its length, its extension kept.
    pub fn file_name(&self, name: &str) -> String {
        use unicode_normalization::UnicodeNormalization as _;
        let cleaned: String = name
            .nfc()
            .map(|c| {
                if c == '/' || c.is_control() || self.forbidden.contains(c) {
                    '_'
                } else {
                    c
                }
            })
            .collect();
        let cleaned = cleaned.trim();
        let cleaned = if cleaned.is_empty() || cleaned == "." || cleaned == ".." {
            "attachment"
        } else {
            cleaned
        };
        if cleaned.len() <= self.max_name {
            return cleaned.to_owned();
        }
        // Too long: the stem shortened, the extension kept.
        let (stem, ext) = match cleaned.rsplit_once('.') {
            Some((s, e)) if !s.is_empty() && e.len() <= 16 => (s, format!(".{e}")),
            _ => (cleaned, String::new()),
        };
        let mut end = self.max_name.saturating_sub(ext.len()).min(stem.len());
        while !stem.is_char_boundary(end) {
            end -= 1;
        }
        format!("{}{ext}", &stem[..end])
    }
}

/// The most files listed to attach from, the newest first.
pub const MAX_LISTED_FILES: usize = 200;
/// The largest file attached from the server, in bytes.
pub const MAX_ATTACHED_FILE: usize = 64 * 1024 * 1024;

/// A file on the server, as listed to attach.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ServerFile {
    pub id: String,
    pub name: String,
    pub size: u64,
    pub media_type: String,
    pub blob: String,
}

/// A file kept on the server.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SavedFile {
    pub id: String,
    /// Its name there (the server's, where it renamed it).
    pub name: String,
    /// Where it's seen on the web, where the server says.
    pub web_url: Option<String>,
}

impl Session {
    /// The sign-in's account with files, where the server has one.
    pub fn file_account(&self) -> Option<&FileAccount> {
        self.files.as_ref()
    }

    /// Keeps `bytes` as a file named `name` of type `kind` in the files
    /// account's attachments directory.
    pub fn save_file(
        &self,
        name: &str,
        kind: &str,
        reader: Box<dyn std::io::Read + Send>,
        len: u64,
    ) -> Result<SavedFile> {
        let files = self
            .file_account()
            .with_context(|| t!("sync-jmap-this-jmap-server-keeps-no-files"))?
            .clone();
        let blob = self.upload_reader_in(&files.account, reader, len, kind)?;
        let directory = self.attachments_directory(&files)?;
        let name = files.file_name(name);
        let kind = if valid_media_type(kind) {
            kind.to_ascii_lowercase()
        } else {
            "application/octet-stream".into()
        };
        let v = self.one(
            "FileNode/set",
            json!({
                "accountId": files.account,
                "onExists": "rename",
                "create": { "f": {
                    "@type": "File",
                    "name": name,
                    "parentId": directory,
                    "blobId": blob,
                    "mediaType": kind,
                } },
            }),
        )?;
        if let Some(e) = v["notCreated"].get("f") {
            bail!(t!(
                "sync-jmap-the-server-didnt-keep-the-file",
                error = set_error(e)
            ));
        }
        let made = &v["created"]["f"];
        let id = made["id"]
            .as_str()
            .filter(|i| !i.is_empty() && i.len() <= 255)
            .with_context(|| t!("sync-jmap-the-server-didnt-say-where-it"))?
            .to_owned();
        let name = made["name"]
            .as_str()
            .map(|n| n.chars().filter(|c| !c.is_control()).take(1024).collect())
            .unwrap_or(name);
        Ok(SavedFile {
            web_url: files
                .web_url_template
                .as_deref()
                .map(|t| expand_template(t, &[("id", &id)])),
            id,
            name,
        })
    }

    /// The newest files of the files account (FileNode/query for files,
    /// newest changed first where the server sorts so, §3.6.2), at most
    /// `MAX_LISTED_FILES`; those the sign-in can't read (no name or blob,
    /// §6) left out.
    pub fn recent_files(&self) -> Result<Vec<ServerFile>> {
        let files = self
            .file_account()
            .with_context(|| t!("sync-jmap-this-jmap-server-keeps-no-files"))?
            .clone();
        let query = |sort: bool| {
            let mut args = json!({
                "accountId": files.account,
                "filter": { "nodeType": "File" },
                "limit": MAX_LISTED_FILES,
            });
            if sort {
                args["sort"] = json!([{ "property": "modified", "isAscending": false }]);
            }
            self.one("FileNode/query", args)
        };
        let v = match query(true) {
            Err(e)
                if e.downcast_ref::<MethodError>()
                    .is_some_and(|m| m.is("unsupportedSort")) =>
            {
                query(false)?
            }
            other => other?,
        };
        let ids: Vec<String> = v["ids"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|i| i.as_str().filter(|i| i.len() <= 255).map(str::to_owned))
            .take(MAX_LISTED_FILES)
            .collect();
        let mut out = Vec::with_capacity(ids.len());
        for chunk in ids.chunks(self.max_get()) {
            let v = self.one(
                "FileNode/get",
                json!({
                    "accountId": files.account,
                    "ids": chunk,
                    "properties": ["id", "name", "size", "mediaType", "blobId"],
                }),
            )?;
            for n in v["list"].as_array().into_iter().flatten() {
                let text = |k: &str, most: usize| {
                    n[k].as_str()
                        .map(|t| {
                            t.chars()
                                .filter(|c| !c.is_control())
                                .take(most)
                                .collect::<String>()
                        })
                        .filter(|t| !t.is_empty())
                };
                let (Some(id), Some(name), Some(blob)) =
                    (text("id", 255), text("name", 1024), text("blobId", 255))
                else {
                    continue;
                };
                out.push(ServerFile {
                    id,
                    name,
                    size: n["size"].as_u64().unwrap_or(0),
                    media_type: text("mediaType", 127)
                        .filter(|t| valid_media_type(t))
                        .unwrap_or_else(|| "application/octet-stream".into()),
                    blob,
                });
            }
        }
        // In the query's order (a /get may answer in its own).
        out.sort_by_key(|f| ids.iter().position(|i| *i == f.id));
        Ok(out)
    }

    /// A file's bytes, refused past `MAX_ATTACHED_FILE`.
    pub fn file_bytes(&self, file: &ServerFile) -> Result<Vec<u8>> {
        let files = self
            .file_account()
            .with_context(|| t!("sync-jmap-this-jmap-server-keeps-no-files"))?;
        ensure!(
            file.size as usize <= MAX_ATTACHED_FILE,
            t!("sync-jmap-the-file-is-too-large-to-attach")
        );
        self.download_in(
            &files.account,
            &file.blob,
            &file.name,
            &file.media_type,
            MAX_ATTACHED_FILE,
        )
    }

    /// The attachments directory's id, made where it's missing.
    fn attachments_directory(&self, files: &FileAccount) -> Result<String> {
        let parent = self.attachments_parent(files)?;
        let v = self.one(
            "FileNode/set",
            json!({
                "accountId": files.account,
                "create": { "d": {
                    "@type": "Directory",
                    "name": ATTACHMENTS_DIRECTORY,
                    "parentId": parent,
                } },
            }),
        )?;
        if let Some(id) = v["created"]["d"]["id"].as_str() {
            return Ok(id.to_owned());
        }
        // There already (§3.4: the sibling's id comes with the error).
        let e = &v["notCreated"]["d"];
        match (e["type"].as_str(), e["existingId"].as_str()) {
            (Some("alreadyExists"), Some(id)) => Ok(id.to_owned()),
            _ => bail!(t!(
                "sync-jmap-the-server-didnt-keep-the-file",
                error = set_error(e)
            )),
        }
    }

    /// Where the attachments directory goes: inside the `documents`
    /// directory, else at the top where the account allows, else inside
    /// the `home` or `root` one.
    fn attachments_parent(&self, files: &FileAccount) -> Result<Option<String>> {
        let with_role = |role: &str| -> Result<Option<String>> {
            let v = match self.one(
                "FileNode/query",
                json!({ "accountId": files.account, "filter": { "role": role }, "limit": 1 }),
            ) {
                Ok(v) => v,
                Err(e)
                    if e.downcast_ref::<MethodError>()
                        .is_some_and(|m| m.is("unsupportedFilter")) =>
                {
                    return Ok(None);
                }
                Err(e) => return Err(e),
            };
            Ok(v["ids"][0].as_str().map(str::to_owned))
        };
        if let Some(id) = with_role("documents")? {
            return Ok(Some(id));
        }
        if files.may_create_top_level {
            return Ok(None);
        }
        for role in ["home", "root"] {
            if let Some(id) = with_role(role)? {
                return Ok(Some(id));
            }
        }
        bail!(t!("sync-jmap-the-server-has-no-place-for-files"))
    }
}

/// A media type as RFC 6838 §4.2 writes one (`type/subtype`, restricted
/// names), which FileNode/set refuses otherwise (§3.1.3).
fn valid_media_type(kind: &str) -> bool {
    let name = |s: &str| {
        !s.is_empty()
            && s.len() <= 127
            && s.as_bytes()[0].is_ascii_alphanumeric()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"!#$&-^_.+".contains(&b))
    };
    kind.split_once('/')
        .is_some_and(|(t, s)| name(t) && name(s))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_account_is_read_from_the_session() {
        let v = json!({
            "capabilities": { FILENODE: {} },
            "accounts": { "u1": { "accountCapabilities": { FILENODE: {
                "maxSizeFileNodeName": 20, "forbiddenNameChars": ":*",
                "mayCreateTopLevelFileNode": true,
                "webUrlTemplate": "https://files.example/view/{id}",
            } } } },
            "primaryAccounts": {},
        });
        let files = FileAccount::read(&v, "u1").unwrap();
        assert_eq!(files.account, "u1");
        assert!(files.may_create_top_level);
        // The RFC's floor for names, whatever the server says.
        assert_eq!(files.max_name, MIN_NAME);
        assert!(FileAccount::read(&json!({ "capabilities": {} }), "u1").is_none());
    }

    #[test]
    fn names_are_made_fit_for_the_server() {
        let files = FileAccount {
            max_name: 100,
            forbidden: ":*".into(),
            ..Default::default()
        };
        assert_eq!(files.file_name("a/b:c*.pdf"), "a_b_c_.pdf");
        assert_eq!(files.file_name(".."), "attachment");
        assert_eq!(files.file_name(" \u{7} "), "_");
        // NFD in, NFC out.
        assert_eq!(files.file_name("e\u{301}.txt"), "\u{e9}.txt");
        let long = files.file_name(&format!("{}.docx", "é".repeat(200)));
        assert!(long.len() <= 100 && long.ends_with(".docx"), "{long}");
    }

    #[test]
    fn media_types_are_checked() {
        assert!(valid_media_type("application/pdf"));
        assert!(valid_media_type("image/svg+xml"));
        assert!(!valid_media_type("text/plain; charset=utf-8"));
        assert!(!valid_media_type("nonsense"));
    }
}
