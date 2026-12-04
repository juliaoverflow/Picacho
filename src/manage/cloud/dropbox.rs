//! Large attachments in Dropbox: connected once in the browser (OAuth 2
//! with PKCE, as Picacho's own Dropbox app, `PICACHO_DROPBOX_APP_KEY`),
//! its refresh token kept in the keychain and a short-lived access token
//! asked for each time files are shared. Files up to a piece's size go in
//! one request, larger ones in an upload session read a piece at a time;
//! each gets a public, view-only link.
use super::{Upload, answer_json, message_folder};
use crate::manage::composing::{CloudKind, CloudStorage};
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::path::Path;
use std::time::Duration;

/// Dropbox's API (RPC) and content (upload) servers, and its sign-in page.
pub const API: &str = "https://api.dropboxapi.com";
pub const CONTENT: &str = "https://content.dropboxapi.com";
pub const AUTHORIZE: &str = "https://www.dropbox.com/oauth2/authorize";

/// The build's registration with Dropbox (Settings → Developer → Config).
pub const APP_KEY: &str = "PICACHO_DROPBOX_APP_KEY";

/// Bytes sent in each request of an upload session: a multiple of 4 MiB,
/// as Dropbox prefers, and what a request holds in memory.
const PIECE: usize = 8 * 1024 * 1024;
/// The most pages of a folder's listing read.
const MAX_LIST_PAGES: usize = 20;

/// What the keychain keeps for Dropbox (`outgoing::CLOUD_SECRET`, as
/// JSON): the refresh token, and the app it was given to.
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Kept {
    pub refresh_token: String,
    pub app_key: String,
}

impl Kept {
    pub fn parse(text: &str) -> Option<Self> {
        serde_json::from_str::<Kept>(text)
            .ok()
            .filter(|k| !k.refresh_token.is_empty() && !k.app_key.is_empty())
    }
}

impl Drop for Kept {
    fn drop(&mut self) {
        use zeroize::Zeroize as _;
        self.refresh_token.zeroize();
    }
}

impl std::fmt::Debug for Kept {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Kept")
            .field("app_key", &self.app_key)
            .finish_non_exhaustive()
    }
}

/// A web client for Dropbox: its public servers only, no redirects (a
/// token never goes elsewhere), https only.
pub fn client(tls: native_tls::TlsConnector) -> Result<reqwest::blocking::Client> {
    Ok(crate::sync::trust::http_client_public(tls)
        .timeout(Duration::from_secs(600))
        .connect_timeout(Duration::from_secs(15))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
        .https_only(!cfg!(test))
        .build()?)
}

/// What Dropbox gave for a sign-in: the tokens, and the account.
pub struct Tokens {
    pub access_token: zeroize::Zeroizing<String>,
    pub refresh_token: zeroize::Zeroizing<String>,
}

/// Redeems a browser sign-in's code (`api` is `API`, another server in
/// tests).
pub fn redeem(
    http: &reqwest::blocking::Client,
    api: &str,
    app_key: &str,
    code: &str,
    verifier: &str,
    redirect: &str,
) -> Result<Tokens> {
    let answer = token_request(
        http,
        api,
        &[
            ("grant_type", "authorization_code"),
            ("code", code),
            ("code_verifier", verifier),
            ("client_id", app_key),
            ("redirect_uri", redirect),
        ],
    )?;
    let refresh = answer["refresh_token"]
        .as_str()
        .filter(|t| !t.is_empty())
        .context(t!("manage-cloud-dropbox-no-token"))?;
    Ok(Tokens {
        access_token: access_token(&answer)?,
        refresh_token: zeroize::Zeroizing::new(refresh.to_owned()),
    })
}

/// A new access token from the kept refresh token.
pub fn refresh(
    http: &reqwest::blocking::Client,
    api: &str,
    kept: &Kept,
) -> Result<zeroize::Zeroizing<String>> {
    let answer = token_request(
        http,
        api,
        &[
            ("grant_type", "refresh_token"),
            ("refresh_token", &kept.refresh_token),
            ("client_id", &kept.app_key),
        ],
    )?;
    access_token(&answer)
}

fn access_token(answer: &serde_json::Value) -> Result<zeroize::Zeroizing<String>> {
    let token = answer["access_token"]
        .as_str()
        .filter(|t| !t.is_empty() && t.len() < 4096)
        .context(t!("manage-cloud-dropbox-no-token"))?;
    Ok(zeroize::Zeroizing::new(token.to_owned()))
}

fn token_request(
    http: &reqwest::blocking::Client,
    api: &str,
    form: &[(&str, &str)],
) -> Result<serde_json::Value> {
    let response = http
        .post(format!("{}/oauth2/token", api.trim_end_matches('/')))
        .form(form)
        .send()?;
    let status = response.status();
    let answer = answer_json(response);
    if status.is_success() {
        return Ok(answer);
    }
    // invalid_grant: the token was revoked, or the app's access removed.
    if answer["error"].as_str() == Some("invalid_grant") || status.as_u16() == 401 {
        bail!(t!("manage-cloud-dropbox-connect-again"));
    }
    match answer["error_description"]
        .as_str()
        .or(answer["error"].as_str())
    {
        Some(m) if !m.trim().is_empty() => bail!(t!(
            "manage-outgoing-cloud-server-said",
            message = m.trim().chars().take(300).collect::<String>()
        )),
        _ => bail!(t!(
            "manage-outgoing-cloud-server-answered",
            status = status.as_u16()
        )),
    }
}

/// Ends the access `token` gives (and the refresh token's with it):
/// Dropbox no longer lists Picacho as connected.
pub fn revoke(http: &reqwest::blocking::Client, api: &str, token: &str) -> Result<()> {
    let response = http
        .post(format!("{}/2/auth/token/revoke", api.trim_end_matches('/')))
        .bearer_auth(token)
        .header("Content-Type", "application/json")
        .body("null")
        .send()?;
    ensure!(
        response.status().is_success() || response.status().as_u16() == 401,
        t!(
            "manage-outgoing-cloud-server-answered",
            status = response.status().as_u16()
        )
    );
    Ok(())
}

/// JSON for Dropbox's `Dropbox-API-Arg` header, which must be ASCII:
/// everything else written as `\uXXXX` (surrogate pairs past the BMP).
fn header_json(value: &serde_json::Value) -> String {
    let text = value.to_string();
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_ascii() && !c.is_ascii_control() {
            out.push(c);
        } else {
            let mut units = [0u16; 2];
            for unit in c.encode_utf16(&mut units) {
                out.push_str(&format!("\\u{unit:04x}"));
            }
        }
    }
    out
}

/// Uploads files to a Dropbox and makes links to them.
pub struct Dropbox {
    http: reqwest::blocking::Client,
    token: zeroize::Zeroizing<String>,
    api: String,
    content: String,
    storage: CloudStorage,
    /// This message's folder, made with its first file.
    folder: RefCell<Option<Vec<String>>>,
    piece: usize,
}

impl Dropbox {
    /// With an access token (from `refresh`); `api` and `content` are
    /// `API` and `CONTENT`, another server in tests.
    pub fn new(
        storage: &CloudStorage,
        http: reqwest::blocking::Client,
        token: zeroize::Zeroizing<String>,
        api: &str,
        content: &str,
    ) -> Result<Self> {
        ensure!(
            storage.kind == CloudKind::Dropbox && !token.is_empty(),
            t!("manage-outgoing-cloud-not-set-up")
        );
        Ok(Self {
            http,
            token,
            api: api.trim_end_matches('/').to_owned(),
            content: content.trim_end_matches('/').to_owned(),
            storage: storage.clone(),
            folder: RefCell::new(None),
            piece: PIECE,
        })
    }

    /// An RPC call: JSON in, JSON out.
    fn rpc(&self, route: &str, args: &serde_json::Value) -> Result<serde_json::Value> {
        let response = self
            .http
            .post(format!("{}/2/{route}", self.api))
            .bearer_auth(&*self.token)
            .header("Content-Type", "application/json")
            .body(args.to_string())
            .send()?;
        Self::answer(response)
    }

    /// A content call: its arguments in the header, the bytes as the body.
    fn content_call(
        &self,
        route: &str,
        args: &serde_json::Value,
        body: reqwest::blocking::Body,
    ) -> Result<serde_json::Value> {
        let response = self
            .http
            .post(format!("{}/2/{route}", self.content))
            .bearer_auth(&*self.token)
            .header("Dropbox-API-Arg", header_json(args))
            .header("Content-Type", "application/octet-stream")
            .body(body)
            .send()?;
        Self::answer(response)
    }

    fn answer(response: reqwest::blocking::Response) -> Result<serde_json::Value> {
        let status = response.status().as_u16();
        let answer = answer_json(response);
        if (200..300).contains(&status) {
            return Ok(answer);
        }
        Err(Refused { status, answer }.into())
    }

    /// Checks the Dropbox can be reached with its token.
    pub fn check(&self) -> Result<String> {
        let account = self
            .rpc("users/get_current_account", &serde_json::Value::Null)
            .map_err(explain)?;
        Ok(account["email"]
            .as_str()
            .or(account["name"]["display_name"].as_str())
            .unwrap_or_default()
            .chars()
            .take(320)
            .collect())
    }

    fn folder(&self) -> Vec<String> {
        self.folder
            .borrow_mut()
            .get_or_insert_with(|| message_folder(&self.storage.folder))
            .clone()
    }

    /// Uploads `local` as `name` and returns its link.
    pub fn share(&self, local: &Path, name: &str) -> Result<String> {
        self.share_upload(Upload::open(local)?, name)
    }

    fn share_upload(&self, upload: Upload, name: &str) -> Result<String> {
        let name = crate::manage::backend::opened::safe_file_name(name);
        let file = self.upload(upload, &self.folder(), &name)?;
        let target = file["id"]
            .as_str()
            .or(file["path_lower"].as_str())
            .filter(|s| !s.is_empty())
            .context(t!("manage-outgoing-cloud-no-link"))?
            .to_owned();
        self.link(&target)
    }

    /// Uploads `local` as `name` in `folder` (a backup: no link is made).
    pub fn put(&self, local: &Path, folder: &[String], name: &str) -> Result<()> {
        let name = crate::manage::backend::opened::safe_file_name(name);
        self.upload(Upload::open(local)?, folder, &name).map(drop)
    }

    /// The names of the files directly in `folder` (none where it isn't
    /// there yet).
    pub fn list(&self, folder: &[String]) -> Result<Vec<String>> {
        let mut names = Vec::new();
        let first = self.rpc(
            "files/list_folder",
            &serde_json::json!({"path": path_of(folder, None), "recursive": false}),
        );
        let mut page = match first {
            Ok(page) => page,
            Err(e)
                if e.downcast_ref::<Refused>()
                    .is_some_and(|r| r.summary().contains("not_found")) =>
            {
                return Ok(names);
            }
            Err(e) => return Err(explain(e)),
        };
        for _ in 0..MAX_LIST_PAGES {
            if let Some(entries) = page["entries"].as_array() {
                names.extend(
                    entries
                        .iter()
                        .filter(|e| e[".tag"] == "file")
                        .filter_map(|e| e["name"].as_str())
                        .map(str::to_owned),
                );
            }
            let cursor = page["cursor"].as_str().unwrap_or_default().to_owned();
            if page["has_more"] != true || cursor.is_empty() {
                break;
            }
            page = self
                .rpc(
                    "files/list_folder/continue",
                    &serde_json::json!({"cursor": cursor}),
                )
                .map_err(explain)?;
        }
        Ok(names)
    }

    /// Deletes the file `name` in `folder` (one already gone is no error).
    pub fn delete(&self, folder: &[String], name: &str) -> Result<()> {
        match self.rpc(
            "files/delete_v2",
            &serde_json::json!({"path": path_of(folder, Some(name))}),
        ) {
            Ok(_) => Ok(()),
            Err(e)
                if e.downcast_ref::<Refused>()
                    .is_some_and(|r| r.summary().contains("not_found")) =>
            {
                Ok(())
            }
            Err(e) => Err(explain(e)),
        }
    }

    /// Uploads `upload` as `name` in `folder` (renamed where one is there
    /// already); returns the file's metadata.
    fn upload(
        &self,
        mut upload: Upload,
        folder: &[String],
        name: &str,
    ) -> Result<serde_json::Value> {
        let commit = serde_json::json!({
            "path": path_of(folder, Some(name)),
            "mode": "add",
            "autorename": true,
            "mute": true,
        });
        let file = if upload.len <= self.piece as u64 {
            self.content_call("files/upload", &commit, upload.body())
        } else {
            (|| {
                let first = upload.chunk(self.piece)?;
                let mut offset = first.len() as u64;
                let started = self.content_call(
                    "files/upload_session/start",
                    &serde_json::json!({"close": false}),
                    first.into(),
                )?;
                let session = started["session_id"]
                    .as_str()
                    .filter(|s| !s.is_empty())
                    .context(t!("manage-outgoing-cloud-no-link"))?
                    .to_owned();
                loop {
                    let piece = upload.chunk(self.piece)?;
                    let cursor = serde_json::json!({"session_id": session, "offset": offset});
                    if piece.len() < self.piece {
                        break self.content_call(
                            "files/upload_session/finish",
                            &serde_json::json!({"cursor": cursor, "commit": commit}),
                            piece.into(),
                        );
                    }
                    offset += piece.len() as u64;
                    self.content_call(
                        "files/upload_session/append_v2",
                        &serde_json::json!({"cursor": cursor, "close": false}),
                        piece.into(),
                    )?;
                }
            })()
        }
        .map_err(explain)?;
        Ok(file)
    }

    /// A public, view-only link to the file at `target` (its id or path):
    /// ending after the days set where the plan allows it, else without an
    /// end; one already made is used as it is.
    fn link(&self, target: &str) -> Result<String> {
        let mut settings = serde_json::json!({"audience": "public", "access": "viewer"});
        if self.storage.expire_days > 0 {
            let until =
                chrono::Utc::now() + chrono::Duration::days(i64::from(self.storage.expire_days));
            settings["expires"] = until
                .to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
                .into();
        }
        let mut tries = vec![Some(settings.clone())];
        if self.storage.expire_days > 0 {
            if let Some(o) = settings.as_object_mut() {
                o.remove("expires");
            }
            tries.push(Some(settings));
        }
        // A team's policy may allow only its own kind of link.
        tries.push(None);
        let mut last = None;
        for settings in tries {
            let mut args = serde_json::json!({"path": target});
            if let Some(s) = settings {
                args["settings"] = s;
            }
            match self.rpc("sharing/create_shared_link_with_settings", &args) {
                Ok(answer) => return link_url(&answer),
                Err(e) => {
                    let Some(refused) = e.downcast_ref::<Refused>() else {
                        return Err(e);
                    };
                    let summary = refused.summary();
                    if summary.starts_with("shared_link_already_exists") {
                        let existing =
                            &refused.answer["error"]["shared_link_already_exists"]["metadata"];
                        if existing.is_object() {
                            return link_url(existing);
                        }
                        let listed = self
                            .rpc(
                                "sharing/list_shared_links",
                                &serde_json::json!({"path": target, "direct_only": true}),
                            )
                            .map_err(explain)?;
                        return link_url(&listed["links"][0]);
                    }
                    if !summary.starts_with("settings_error") && !summary.contains("access_denied")
                    {
                        return Err(explain(e));
                    }
                    last = Some(e);
                }
            }
        }
        Err(explain(last.unwrap_or_else(|| {
            anyhow::anyhow!(t!("manage-outgoing-cloud-no-link"))
        })))
    }
}

/// A Dropbox path: `/` and each of `folder`'s parts, then `name`'s.
fn path_of(folder: &[String], name: Option<&str>) -> String {
    let mut path = String::new();
    for segment in folder.iter().map(String::as_str).chain(name) {
        path.push('/');
        path.push_str(segment);
    }
    path
}

fn link_url(answer: &serde_json::Value) -> Result<String> {
    answer["url"]
        .as_str()
        .filter(|u| u.starts_with("https://"))
        .map(str::to_owned)
        .context(t!("manage-outgoing-cloud-no-link"))
}

/// Dropbox refused a call: its status and answer.
#[derive(Debug)]
struct Refused {
    status: u16,
    answer: serde_json::Value,
}

impl Refused {
    /// Dropbox's `error_summary` ("path/insufficient_space/..").
    fn summary(&self) -> String {
        self.answer["error_summary"]
            .as_str()
            .unwrap_or_default()
            .chars()
            .take(300)
            .collect()
    }
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.status, self.summary())
    }
}

impl std::error::Error for Refused {}

/// A refusal as people read it: signed out, full, or what Dropbox said.
fn explain(e: anyhow::Error) -> anyhow::Error {
    let Some(r) = e.downcast_ref::<Refused>() else {
        return e;
    };
    let summary = r.summary();
    match r.status {
        401 => anyhow::anyhow!(t!("manage-cloud-dropbox-connect-again")),
        _ if summary.contains("insufficient_space") => {
            anyhow::anyhow!(t!("manage-outgoing-cloud-full"))
        }
        429 => anyhow::anyhow!(t!("manage-cloud-too-many-requests")),
        _ if !summary.trim().is_empty() => anyhow::anyhow!(t!(
            "manage-outgoing-cloud-server-said",
            message = summary.trim_end_matches(['.', '/']).to_owned()
        )),
        code => anyhow::anyhow!(t!("manage-outgoing-cloud-server-answered", status = code)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::outgoing::test_server;

    fn storage() -> CloudStorage {
        CloudStorage {
            kind: CloudKind::Dropbox,
            user: "sam@example.com".into(),
            folder: "Mail".into(),
            expire_days: 7,
            ..CloudStorage::default()
        }
    }

    fn http() -> reqwest::blocking::Client {
        client(native_tls::TlsConnector::new().unwrap()).unwrap()
    }

    #[test]
    fn header_arguments_are_ascii() {
        assert_eq!(
            header_json(&serde_json::json!({"path": "/é😀\u{7}"})),
            r#"{"path":"/\u00e9\ud83d\ude00\u0007"}"#
        );
    }

    #[test]
    fn tokens_are_redeemed_and_refreshed() {
        let (base, seen) = test_server(|_, path, _| {
            match path {
            "/oauth2/token" => (
                "200 OK".into(),
                String::new(),
                r#"{"access_token":"sl.A","token_type":"bearer","expires_in":14400,"refresh_token":"R1","account_id":"dbid:1"}"#.into(),
            ),
            _ => ("404 Not Found".into(), String::new(), String::new()),
        }
        });
        let tokens = redeem(
            &http(),
            &base,
            "key",
            "code",
            "verifier",
            "http://127.0.0.1:1/",
        )
        .unwrap();
        assert_eq!(tokens.access_token.as_str(), "sl.A");
        assert_eq!(tokens.refresh_token.as_str(), "R1");
        let kept = Kept {
            refresh_token: "R1".into(),
            app_key: "key".into(),
        };
        assert_eq!(refresh(&http(), &base, &kept).unwrap().as_str(), "sl.A");
        assert!(seen.lock().unwrap()[0].starts_with("POST /oauth2/token "));
        assert!(Kept::parse(&serde_json::to_string(&kept).unwrap()).is_some());
        assert!(Kept::parse(r#"{"refresh_token":"","app_key":"k"}"#).is_none());
        assert!(!format!("{kept:?}").contains("R1"), "never in logs");
        // Revoked: connect again.
        let (base, _) = test_server(|_, _, _| {
            (
                "400 Bad Request".into(),
                String::new(),
                r#"{"error":"invalid_grant","error_description":"refresh token is invalid or revoked"}"#.into(),
            )
        });
        assert_eq!(
            format!("{:#}", refresh(&http(), &base, &kept).unwrap_err()),
            t!("manage-cloud-dropbox-connect-again")
        );
    }

    #[test]
    fn small_files_go_in_one_request_and_get_a_public_link() {
        let (base, seen) = test_server(|_, path, _| match path {
            "/2/files/upload" => (
                "200 OK".into(),
                String::new(),
                r#"{"id":"id:abc","path_lower":"/mail/x/a.pdf"}"#.into(),
            ),
            "/2/sharing/create_shared_link_with_settings" => (
                "200 OK".into(),
                String::new(),
                r#"{".tag":"file","url":"https://www.dropbox.com/scl/fi/abc/a.pdf?dl=0"}"#.into(),
            ),
            "/2/users/get_current_account" => (
                "200 OK".into(),
                String::new(),
                r#"{"email":"sam@example.com","name":{"display_name":"Sam"}}"#.into(),
            ),
            _ => ("404 Not Found".into(), String::new(), String::new()),
        });
        let dropbox =
            Dropbox::new(&storage(), http(), "sl.A".to_owned().into(), &base, &base).unwrap();
        assert_eq!(dropbox.check().unwrap(), "sam@example.com");
        assert_eq!(
            dropbox
                .share_upload(Upload::from_bytes(vec![1u8; 300]), "a.pdf")
                .unwrap(),
            "https://www.dropbox.com/scl/fi/abc/a.pdf?dl=0"
        );
        let seen = seen.lock().unwrap().clone();
        assert_eq!(seen[1], "POST /2/files/upload 300 bearer");
        assert!(seen[2].starts_with("POST /2/sharing/create_shared_link_with_settings "));
    }

    /// Backups go in the folder given without a link, are listed page by
    /// page (none where the folder isn't there yet), and old ones deleted.
    #[test]
    fn backups_are_put_listed_and_deleted() {
        let (base, seen) = test_server(|_, path, _| {
            match path {
            "/2/files/upload" => ("200 OK".into(), String::new(), r#"{"id":"id:b"}"#.into()),
            "/2/files/list_folder" => (
                "200 OK".into(),
                String::new(),
                r#"{"entries":[{".tag":"file","name":"a.picacho-backup"},{".tag":"folder","name":"sub"}],"cursor":"C1","has_more":true}"#.into(),
            ),
            "/2/files/list_folder/continue" => (
                "200 OK".into(),
                String::new(),
                r#"{"entries":[{".tag":"file","name":"b.picacho-backup"}],"cursor":"C2","has_more":false}"#.into(),
            ),
            "/2/files/delete_v2" => (
                "409 Conflict".into(),
                String::new(),
                r#"{"error_summary":"path_lookup/not_found/.."}"#.into(),
            ),
            _ => ("404 Not Found".into(), String::new(), String::new()),
        }
        });
        let dropbox =
            Dropbox::new(&storage(), http(), "sl.A".to_owned().into(), &base, &base).unwrap();
        let folder = crate::manage::cloud::backup_folder("Mail");
        dropbox
            .upload(
                Upload::from_bytes(vec![1u8; 5]),
                &folder,
                "a.picacho-backup",
            )
            .unwrap();
        assert_eq!(
            dropbox.list(&folder).unwrap(),
            ["a.picacho-backup", "b.picacho-backup"]
        );
        // Already gone: no error.
        dropbox.delete(&folder, "a.picacho-backup").unwrap();
        let seen = seen.lock().unwrap().clone();
        assert_eq!(seen[0], "POST /2/files/upload 5 bearer");
        assert_eq!(seen.len(), 4, "no link is made: {seen:?}");
        assert_eq!(path_of(&folder, Some("x")), "/Mail/Backups/x");

        let (base, _) = test_server(|_, _, _| {
            (
                "409 Conflict".into(),
                String::new(),
                r#"{"error_summary":"path/not_found/.."}"#.into(),
            )
        });
        let dropbox =
            Dropbox::new(&storage(), http(), "sl.A".to_owned().into(), &base, &base).unwrap();
        assert!(dropbox.list(&folder).unwrap().is_empty());
    }

    #[test]
    fn large_files_go_in_a_session_and_links_fall_back() {
        let (base, seen) = test_server(|_, path, _| {
            match path {
            "/2/files/upload_session/start" => (
                "200 OK".into(),
                String::new(),
                r#"{"session_id":"S1"}"#.into(),
            ),
            "/2/files/upload_session/append_v2" => ("200 OK".into(), String::new(), "null".into()),
            "/2/files/upload_session/finish" => (
                "200 OK".into(),
                String::new(),
                r#"{"id":"id:big"}"#.into(),
            ),
            // Expiring links need a paid plan; then it already exists.
            "/2/sharing/create_shared_link_with_settings" => (
                "409 Conflict".into(),
                String::new(),
                r#"{"error_summary":"settings_error/not_authorized/..","error":{".tag":"settings_error"}}"#.into(),
            ),
            _ => ("404 Not Found".into(), String::new(), String::new()),
        }
        });
        let mut dropbox =
            Dropbox::new(&storage(), http(), "sl.A".to_owned().into(), &base, &base).unwrap();
        dropbox.piece = 4;
        let e = dropbox
            .share_upload(Upload::from_bytes(b"0123456789".to_vec()), "big.iso")
            .unwrap_err();
        assert!(
            format!("{e:#}").contains("settings_error/not_authorized"),
            "{e:#}"
        );
        let seen = seen.lock().unwrap().clone();
        assert_eq!(seen[0], "POST /2/files/upload_session/start 4 bearer");
        assert_eq!(seen[1], "POST /2/files/upload_session/append_v2 4 bearer");
        assert_eq!(seen[2], "POST /2/files/upload_session/finish 2 bearer");
        // With an end, without one, then as the team allows: three tries.
        assert_eq!(seen.len(), 6, "{seen:?}");

        let (base, _) = test_server(|_, path, _| {
            match path {
            "/2/files/upload" => ("200 OK".into(), String::new(), r#"{"id":"id:a"}"#.into()),
            "/2/sharing/create_shared_link_with_settings" => (
                "409 Conflict".into(),
                String::new(),
                r#"{"error_summary":"shared_link_already_exists/metadata/..","error":{".tag":"shared_link_already_exists","shared_link_already_exists":{".tag":"metadata","metadata":{"url":"https://www.dropbox.com/s/old?dl=0"}}}}"#.into(),
            ),
            _ => ("404 Not Found".into(), String::new(), String::new()),
        }
        });
        let dropbox =
            Dropbox::new(&storage(), http(), "sl.A".to_owned().into(), &base, &base).unwrap();
        assert_eq!(
            dropbox
                .share_upload(Upload::from_bytes(b"a".to_vec()), "a")
                .unwrap(),
            "https://www.dropbox.com/s/old?dl=0"
        );
        // Full; signed out.
        let (base, _) = test_server(|_, path, _| match path {
            "/2/files/upload" => (
                "409 Conflict".into(),
                String::new(),
                r#"{"error_summary":"path/insufficient_space/.."}"#.into(),
            ),
            _ => (
                "401 Unauthorized".into(),
                String::new(),
                r#"{"error_summary":"expired_access_token/"}"#.into(),
            ),
        });
        let dropbox =
            Dropbox::new(&storage(), http(), "sl.A".to_owned().into(), &base, &base).unwrap();
        assert_eq!(
            format!(
                "{:#}",
                dropbox
                    .share_upload(Upload::from_bytes(b"a".to_vec()), "a")
                    .unwrap_err()
            ),
            t!("manage-outgoing-cloud-full")
        );
        assert_eq!(
            format!("{:#}", dropbox.check().unwrap_err()),
            t!("manage-cloud-dropbox-connect-again")
        );
    }
}
