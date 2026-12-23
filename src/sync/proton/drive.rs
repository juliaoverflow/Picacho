//! Large attachments shared from a Proton account's Proton Drive, through
//! the bridge's Drive client over the account's own session: no sign-in of
//! its own. Each file is encrypted on this computer (its node and content
//! keys, its name, its blocks) before it leaves, uploaded into a folder of
//! the message's own under the folder set (`Picacho` when none), and given
//! a public, view-only link whose password Proton Drive puts after the `#`
//! (so it is never sent to Proton's servers when the link is opened).
//!
//! Picacho identifies to Drive honestly, as a third-party client
//! (`external-drive-picacho@<version>`).
use super::{ProtonError, Session, block_on, explain};
use anyhow::{Context, Result, anyhow, ensure};
use protected_email_bridge::config::{DriveConfig, ExternalClient, MobileConfig};
use protected_email_bridge::drive::{self, ConflictDetails, DriveClient, upload::UploadParams};
use protected_email_bridge::mobile::MobileSession;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context as TaskContext, Poll};

/// My files, browsed: listed, downloaded, uploaded, renamed, trashed.
#[path = "drive_browse.rs"]
pub mod browse;
#[path = "drive_pim.rs"]
pub mod pim;

/// The domain of Proton Drive's storage hosts, pinned as the API's are.
const STORAGE_DOMAIN: &str = "proton.me";
/// Where Proton Drive's public links are opened.
const PUBLIC_LINK_BASE: &str = "https://drive.proton.me";
/// The notation that carries a signature's context (Proton's).
pub(super) const SIG_CONTEXT_NOTATION: &str = "context@proton.ch";
/// The longest a Proton Drive link can be set to work for.
pub const MAX_LINK_DAYS: u32 = 90;
/// Bytes read ahead of the upload: each piece, and how many wait.
const PIECE: usize = 1024 * 1024;
const PIECES_AHEAD: usize = 4;

fn drive_config() -> DriveConfig {
    DriveConfig {
        // The session's own API (Proton serves Drive under it too).
        file_api_base_url: None,
        file_product_token: "drive".into(),
        file_public_link_base_url: PUBLIC_LINK_BASE.into(),
        doc_media_type: "application/vnd.proton.doc".into(),
        sheet_media_type: "application/vnd.proton.sheet".into(),
        empty_folder_placeholder_name: ".keep".into(),
        sig_context_notation: SIG_CONTEXT_NOTATION.into(),
        // Proton's keys for its storage hosts too, as Proton's apps pin
        // every `*.proton.me` host; mismatches reported as the API's are.
        storage_tls_pins: super::routing::pins(),
        storage_pinned_domains: vec![STORAGE_DOMAIN.into()],
        external_client: Some(ExternalClient {
            name: "picacho".into(),
            version: env!("CARGO_PKG_VERSION").into(),
            channel: None,
            suffix: None,
        }),
        ..Default::default()
    }
}

/// The client UID of this run's drafts: a draft left by a failed upload is
/// recognized as Picacho's own and replaced.
fn client_uid() -> String {
    static UID: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    UID.get_or_init(|| format!("picacho-{}", uuid::Uuid::new_v4().simple()))
        .clone()
}

/// A Drive failure, said as people read it: full, or Proton's own reason.
fn explained(e: ProtonError) -> anyhow::Error {
    if drive::is_quota_exceeded(&e) {
        return anyhow!(t!("manage-outgoing-cloud-full"));
    }
    explain(e)
}

impl Session {
    /// The account's Drive client, made on first use and kept for the
    /// session (it keeps the keys it unlocked). Its requests go over the
    /// account's session, whose renewed tokens `renewed` hands over.
    fn drive_client(&self) -> Result<Arc<DriveClient>> {
        let mut kept = self.drive.lock().unwrap();
        if let Some(d) = kept.as_ref() {
            return Ok(d.clone());
        }
        self.check_drive_scope(&self.ctx.client)?;
        let mobile = self.mobile_session()?;
        let client = Arc::new(
            DriveClient::new(mobile, Arc::new(drive_config()))
                .map_err(explained)?
                .with_client_uid(client_uid()),
        );
        *kept = Some(client.clone());
        Ok(client)
    }

    /// The account's session as the library's other clients (Drive's,
    /// Meet's) take it, made on first use and kept: its keys unlocked with
    /// the salted key passphrase kept, its addresses and keys read.
    pub(super) fn mobile_session(&self) -> Result<Arc<MobileSession>> {
        let mut kept = self.mobile.lock().unwrap();
        if let Some(m) = kept.as_ref() {
            return Ok(m.clone());
        }
        let salted = zeroize::Zeroizing::new(
            base64::Engine::decode(
                &base64::engine::general_purpose::STANDARD,
                &self.saved.lock().unwrap().key,
            )
            .map_err(|_| anyhow!(t!("sync-proton-sign-in-to-proton-again")))?,
        );
        let mobile = MobileSession::open(
            self.ctx.client.clone(),
            Arc::new(MobileConfig {
                sig_context_notation: SIG_CONTEXT_NOTATION.into(),
                ..Default::default()
            }),
            &self.ctx.user_id(),
            &salted,
            None,
        )
        .map_err(explained)?;
        // The account's addresses and keys, which sign what is made.
        block_on(protected_email_bridge::mobile::core::refresh(&mobile)).map_err(explained)?;
        *kept = Some(mobile.clone());
        Ok(mobile)
    }

    /// Whether the session may use Drive (`Scopes` includes `drive`); when
    /// Proton doesn't say, Drive's own answers will.
    fn check_drive_scope(&self, api: &protected_email_bridge::api::ApiClient) -> Result<()> {
        use protected_email_bridge::manage::scopes;
        let Ok(mut have) = block_on(scopes::scopes(api)) else {
            return Ok(());
        };
        if have.iter().any(|s| s == "drive") {
            return Ok(());
        }
        have.sort();
        anyhow::bail!(t!(
            "sync-proton-drive-no-access",
            app = api.config().app_version_header(),
            scopes = if have.is_empty() {
                "—".to_owned()
            } else {
                have.join(", ")
            }
        ))
    }

    /// Checks Proton Drive can be reached and written to: its main folder,
    /// made where the account has no Drive yet.
    pub fn drive_check(&self) -> Result<()> {
        let client = self.drive_client()?;
        block_on(client.main_root()).map_err(explained)?;
        Ok(())
    }

    /// What uploads one message's files to Proton Drive: into `folder`
    /// (its parts, made where missing), in a folder of the message's own;
    /// links work for `expire_days` (0: no end; at most `MAX_LINK_DAYS`).
    pub fn drive_sharer(&self, folder: Vec<String>, expire_days: u32) -> Result<DriveShare> {
        Ok(DriveShare {
            client: self.drive_client()?,
            folder,
            expire_days: expire_days.min(MAX_LINK_DAYS),
            target: Mutex::new(None),
        })
    }
}

/// Uploads one message's files to Proton Drive and makes their links.
pub struct DriveShare {
    client: Arc<DriveClient>,
    folder: Vec<String>,
    expire_days: u32,
    /// The volume and this message's folder, made with its first file.
    target: Mutex<Option<(String, String)>>,
}

impl DriveShare {
    /// The volume and this message's folder: each of `folder`'s parts
    /// found or made under the root, the last (the message's own) made.
    async fn target(&self) -> Result<(String, String)> {
        if let Some(t) = self.target.lock().unwrap().clone() {
            return Ok(t);
        }
        let root = self.client.main_root().await.map_err(explained)?;
        let vol = root.volume_id.clone();
        let mut parent = root.node.link_id().to_owned();
        for name in &self.folder {
            parent = match self.client.create_folder(&vol, &parent, name, None).await {
                Ok(id) => id,
                // There already: the one there.
                Err(e) => match ConflictDetails::of(&e).and_then(|c| c.conflict_link_id) {
                    Some(existing) => existing,
                    None => return Err(explained(e)),
                },
            };
        }
        let target = (vol, parent);
        *self.target.lock().unwrap() = Some(target.clone());
        Ok(target)
    }

    /// Uploads `upload` as `name` into the folder (a backup: no link is
    /// made), named apart from a file there already.
    pub fn put(&self, upload: crate::manage::cloud::Upload, name: &str) -> Result<()> {
        let len = upload.len;
        let reader = ChannelReader::start(upload);
        block_on(async {
            let (vol, folder) = self.target().await?;
            let name = self
                .client
                .find_available_name(&vol, &folder, name, false)
                .await
                .map_err(explained)?;
            let params = UploadParams {
                media_type: Some("application/octet-stream".into()),
                name,
                size: Some(len),
                ..Default::default()
            };
            self.client
                .upload_file(&vol, &folder, &params, reader)
                .await
                .map_err(explained)?;
            Ok::<_, anyhow::Error>(())
        })
        .context(t!("manage-cloud-proton-drive-upload-failed"))
    }

    /// The files in the folder: (link id, name).
    async fn files(&self) -> Result<(String, Vec<(String, String)>)> {
        let (vol, folder) = self.target().await?;
        let children = self
            .client
            .list_children(&vol, &folder, false)
            .await
            .map_err(explained)?;
        let files = children
            .iter()
            .filter(|n| n.is_listed() && n.details.is_file())
            .filter_map(|n| Some((n.link_id().to_owned(), n.name().ok()?.to_owned())))
            .collect();
        Ok((vol, files))
    }

    /// The names of the files in the folder.
    pub fn list(&self) -> Result<Vec<String>> {
        block_on(async {
            Ok(self
                .files()
                .await?
                .1
                .into_iter()
                .map(|(_, name)| name)
                .collect())
        })
    }

    /// Moves the file `name` in the folder to Proton Drive's trash (one
    /// already gone is no error).
    pub fn delete(&self, name: &str) -> Result<()> {
        block_on(async {
            let (vol, files) = self.files().await?;
            let ids: Vec<String> = files
                .into_iter()
                .filter(|(_, n)| n == name)
                .map(|(id, _)| id)
                .collect();
            if !ids.is_empty() {
                self.client.trash(&vol, &ids).await.map_err(explained)?;
            }
            Ok(())
        })
    }

    /// Uploads `upload` as `name` and returns its public link.
    pub fn share(&self, upload: crate::manage::cloud::Upload, name: &str) -> Result<String> {
        let len = upload.len;
        let reader = ChannelReader::start(upload);
        block_on(async {
            let (vol, folder) = self.target().await?;
            let name = self
                .client
                .find_available_name(&vol, &folder, name, false)
                .await
                .map_err(explained)?;
            let params = UploadParams {
                media_type: Some(crate::manage::cloud::content_type(&name)),
                name,
                size: Some(len),
                ..Default::default()
            };
            let uploaded = self
                .client
                .upload_file(&vol, &folder, &params, reader)
                .await
                .map_err(explained)?;
            let expires = (self.expire_days > 0)
                .then(|| self.client.now() + i64::from(self.expire_days) * 86_400);
            let link = self
                .client
                .create_public_link(
                    &vol,
                    &uploaded.link_id,
                    drive::permissions::VIEWER,
                    None,
                    expires,
                )
                .await
                .map_err(explained)?;
            Ok::<_, anyhow::Error>(link.link.clone())
        })
        .and_then(|link| {
            ensure!(
                link.starts_with("https://"),
                t!("manage-outgoing-cloud-no-link")
            );
            Ok(link)
        })
        .context(t!("manage-cloud-proton-drive-upload-failed"))
    }
}

/// An attachment read on a thread of its own, a piece at a time, for an
/// upload that reads asynchronously: at most `PIECES_AHEAD` pieces wait in
/// memory, however large the file.
struct ChannelReader {
    pieces: tokio::sync::mpsc::Receiver<std::io::Result<Vec<u8>>>,
    current: Vec<u8>,
    at: usize,
}

impl ChannelReader {
    fn start(mut upload: crate::manage::cloud::Upload) -> Self {
        let (tx, rx) = tokio::sync::mpsc::channel(PIECES_AHEAD);
        crate::sys::thread::Builder::new()
            .name("proton-drive-read".into())
            .spawn(move || {
                loop {
                    let piece = upload.chunk(PIECE);
                    let done = matches!(&piece, Ok(p) if p.is_empty()) || piece.is_err();
                    // The upload gave up: stop reading.
                    if tx.blocking_send(piece).is_err() || done {
                        return;
                    }
                }
            })
            .ok();
        Self {
            pieces: rx,
            current: Vec::new(),
            at: 0,
        }
    }
}

impl tokio::io::AsyncRead for ChannelReader {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut TaskContext<'_>,
        buf: &mut tokio::io::ReadBuf<'_>,
    ) -> Poll<std::io::Result<()>> {
        loop {
            if self.at < self.current.len() {
                let n = buf.remaining().min(self.current.len() - self.at);
                let at = self.at;
                buf.put_slice(&self.current[at..at + n]);
                self.at += n;
                return Poll::Ready(Ok(()));
            }
            match self.pieces.poll_recv(cx) {
                Poll::Pending => return Poll::Pending,
                // The end (or the reading thread couldn't start: nothing).
                Poll::Ready(None) => return Poll::Ready(Ok(())),
                Poll::Ready(Some(Err(e))) => return Poll::Ready(Err(e)),
                Poll::Ready(Some(Ok(piece))) => {
                    if piece.is_empty() {
                        return Poll::Ready(Ok(()));
                    }
                    self.current = piece;
                    self.at = 0;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::AsyncReadExt as _;

    #[test]
    fn attachments_are_read_in_pieces_as_the_upload_asks() {
        let bytes: Vec<u8> = (0..(PIECE * 3 + 17)).map(|i| (i % 251) as u8).collect();
        let upload = crate::manage::cloud::Upload::from_bytes(bytes.clone());
        let mut reader = ChannelReader::start(upload);
        let mut out = Vec::new();
        super::super::runtime()
            .block_on(reader.read_to_end(&mut out))
            .unwrap();
        assert_eq!(out, bytes);
        let mut empty = ChannelReader::start(crate::manage::cloud::Upload::from_bytes(Vec::new()));
        let mut out = Vec::new();
        super::super::runtime()
            .block_on(empty.read_to_end(&mut out))
            .unwrap();
        assert!(out.is_empty());
    }

    #[test]
    fn drive_identifies_as_a_third_party_client() {
        let c = drive_config();
        assert_eq!(c.file_product_token, "drive");
        assert_eq!(c.file_public_link_base_url, "https://drive.proton.me");
        assert!(c.storage_pinned("fra-storage.proton.me"));
        assert!(!c.storage_pinned("storage.example"));
        assert_eq!(c.storage_tls_pins, super::super::routing::pins());
        assert_eq!(c.external_client.as_ref().unwrap().name, "picacho");
        assert!(
            protected_email_bridge::drive::transport::external_app_version(
                &c.file_product_token,
                c.external_client.as_ref().unwrap()
            )
            .unwrap()
            .starts_with("external-drive-picacho@")
        );
        assert!(client_uid().starts_with("picacho-"));
        assert_eq!(client_uid(), client_uid());
    }
}
