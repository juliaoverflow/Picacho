//! Large attachments in an S3 bucket: Amazon S3 or any service speaking
//! its API (Cloudflare R2, Backblaze B2, Wasabi, DigitalOcean Spaces,
//! MinIO, Ceph…). Requests are signed with the access key (SigV4); the
//! secret key never leaves this computer. Files up to a part's size go in
//! one request, larger ones as a multipart upload read a part at a time
//! (abandoned uploads are aborted, so no parts are left to be billed).
//! Links are signed in themselves and work for at most a week, unless the
//! bucket is seen publicly at an address of its own (a public bucket, a
//! CDN), whose links don't end.
use super::sigv4::{self, Signer};
use super::{Upload, answer_text, content_disposition, content_type, message_folder};
use crate::manage::composing::{CloudKind, CloudStorage};
use anyhow::{Context, Result, bail, ensure};
use std::cell::RefCell;
use std::path::Path;
use std::time::Duration;

/// The size of each part of a multipart upload (S3 takes 5 MiB to 5 GiB,
/// at most 10,000 of them): what a request holds in memory.
const PART: usize = 16 * 1024 * 1024;
const MAX_PARTS: u64 = 10_000;
/// The most pages of a folder's listing read (a thousand names each).
const MAX_LIST_PAGES: usize = 20;
/// The longest a signed link works for (SigV4's own limit).
pub const MAX_LINK_DAYS: u32 = 7;

/// Uploads files to an S3 bucket and makes links to them.
pub struct S3 {
    http: reqwest::blocking::Client,
    scheme: String,
    /// The endpoint's host and port, as the `Host` header names it.
    host: String,
    /// The endpoint's own path (a gateway's), encoded, without its last `/`.
    base_path: String,
    region: String,
    bucket: String,
    access_key: String,
    secret_key: zeroize::Zeroizing<String>,
    /// The bucket in the host name (AWS), else first in the path.
    virtual_host: bool,
    public_url: Option<url::Url>,
    /// Seconds a signed link works for.
    expires: u64,
    folder_setting: String,
    /// This message's folder (keys' prefix), made on the first file.
    folder: RefCell<Option<Vec<String>>>,
    part_size: usize,
}

/// The region an endpoint names (AWS's `s3.<region>.amazonaws.com`, the
/// older `s3-<region>`), `auto` for Cloudflare R2, else AWS's first.
pub fn region_for(host: &str) -> String {
    let host = host.to_ascii_lowercase();
    if host.ends_with(".r2.cloudflarestorage.com") {
        return "auto".into();
    }
    if let Some(rest) = host.strip_suffix(".amazonaws.com") {
        let labels: Vec<&str> = rest.split('.').collect();
        for (i, label) in labels.iter().enumerate() {
            if *label == "s3" || label.starts_with("s3-") {
                let named = label
                    .strip_prefix("s3-")
                    .map(str::to_owned)
                    .or_else(|| labels.get(i + 1).map(|r| (*r).to_owned()));
                if let Some(region) = named.filter(|r| {
                    r != "accelerate" && r != "dualstack" && r != "external-1" && valid_region(r)
                }) {
                    return region;
                }
            }
        }
    }
    // Wasabi (s3.<region>.wasabisys.com), DigitalOcean (<region>.digitaloceanspaces.com),
    // Backblaze (s3.<region>.backblazeb2.com) and others name theirs too.
    let labels: Vec<&str> = host.split('.').collect();
    if host.ends_with(".digitaloceanspaces.com") && labels.len() >= 3 {
        return labels[labels.len() - 3].to_owned();
    }
    if (host.ends_with(".wasabisys.com") || host.ends_with(".backblazeb2.com"))
        && labels.len() >= 4
        && labels[labels.len() - 4] == "s3"
    {
        return labels[labels.len() - 3].to_owned();
    }
    "us-east-1".into()
}

fn valid_region(r: &str) -> bool {
    !r.is_empty()
        && r.len() <= 64
        && r.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

/// A bucket name S3 or a service like it could have: letters, digits,
/// dots, dashes and underscores (older and other services allow capitals
/// and underscores; AWS's own rules are narrower).
fn valid_bucket(b: &str) -> bool {
    (3..=255).contains(&b.len())
        && b.chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && !b.starts_with('.')
        && !b.contains("..")
}

/// A bucket name that is a valid DNS label, for AWS's virtual-hosted
/// addresses (with dots, TLS certificates wouldn't match).
fn dns_bucket(b: &str) -> bool {
    (3..=63).contains(&b.len())
        && b.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !b.starts_with('-')
        && !b.ends_with('-')
}

impl S3 {
    pub fn new(
        storage: &CloudStorage,
        secret_key: &str,
        tls: native_tls::TlsConnector,
    ) -> Result<Self> {
        ensure!(
            storage.kind == CloudKind::S3 && storage.configured(),
            t!("manage-outgoing-cloud-not-set-up")
        );
        let invalid = || anyhow::anyhow!(t!("manage-outgoing-cloud-the-address-isnt-valid"));
        let mut text = storage.url.trim().to_owned();
        if !text.contains("://") {
            text = format!("https://{text}");
        }
        let endpoint = url::Url::parse(&text).map_err(|_| invalid())?;
        ensure!(
            matches!(endpoint.scheme(), "https" | "http")
                && endpoint.query().is_none()
                && endpoint.username().is_empty()
                && endpoint.password().is_none(),
            invalid()
        );
        let host_name = endpoint.host_str().ok_or_else(invalid)?.to_owned();
        let bucket = storage.bucket.trim().to_owned();
        ensure!(
            valid_bucket(&bucket),
            t!("manage-cloud-s3-bucket-isnt-valid")
        );
        let region = match storage.region.trim() {
            "" => region_for(&host_name),
            r => r.to_ascii_lowercase(),
        };
        ensure!(
            valid_region(&region),
            t!("manage-cloud-s3-region-isnt-valid")
        );
        let access_key = storage.user.trim().to_owned();
        ensure!(
            !access_key.is_empty()
                && !secret_key.is_empty()
                && access_key.chars().all(|c| c.is_ascii_graphic()),
            t!("manage-cloud-s3-key-refused")
        );
        // The endpoint's own path, each part in SigV4's encoding.
        let base_path: String = endpoint
            .path_segments()
            .map(|segments| {
                segments
                    .filter(|s| !s.is_empty())
                    .map(|s| {
                        let decoded = percent_encoding::percent_decode_str(s).decode_utf8_lossy();
                        format!("/{}", sigv4::encode(&decoded))
                    })
                    .collect()
            })
            .unwrap_or_default();
        let virtual_host =
            host_name.ends_with(".amazonaws.com") && dns_bucket(&bucket) && base_path.is_empty();
        let mut host = if virtual_host {
            format!("{bucket}.{host_name}")
        } else {
            host_name.clone()
        };
        if let Some(port) = endpoint.port() {
            host = format!("{host}:{port}");
        }
        let public_url = match storage.public_url.trim() {
            "" => None,
            p => {
                let u = url::Url::parse(p).map_err(|_| invalid())?;
                ensure!(matches!(u.scheme(), "https" | "http"), invalid());
                Some(u)
            }
        };
        let days = match storage.expire_days {
            0 => MAX_LINK_DAYS,
            d => d.min(MAX_LINK_DAYS),
        };
        // Signed requests can't be replayed elsewhere, but files and
        // links are still the sender's: plain http only on this computer
        // (a MinIO for testing), never across a network.
        let loopback = match endpoint.host() {
            Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
            Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
            Some(url::Host::Domain(d)) => d.eq_ignore_ascii_case("localhost"),
            None => false,
        };
        let http = crate::sync::trust::http_client(tls)
            .timeout(Duration::from_secs(600))
            .connect_timeout(Duration::from_secs(15))
            // A signed request is for its own address: never followed.
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
            .https_only(!(cfg!(test) || loopback))
            .build()?;
        Ok(Self {
            http,
            scheme: endpoint.scheme().to_owned(),
            host,
            base_path,
            region,
            bucket,
            access_key,
            secret_key: zeroize::Zeroizing::new(secret_key.to_owned()),
            virtual_host,
            public_url,
            expires: u64::from(days) * 86_400,
            folder_setting: storage.folder.clone(),
            folder: RefCell::new(None),
            part_size: PART,
        })
    }

    fn signer(&self) -> Signer<'_> {
        Signer {
            access_key: &self.access_key,
            secret_key: &self.secret_key,
            region: &self.region,
            service: "s3",
        }
    }

    /// The path of the object named by `key` (its folders and name), or of
    /// the bucket with none, encoded as sent and signed.
    fn path(&self, key: &[String]) -> String {
        let mut path = self.base_path.clone();
        if !self.virtual_host {
            path.push('/');
            path.push_str(&sigv4::encode(&self.bucket));
        }
        for segment in key {
            path.push('/');
            path.push_str(&sigv4::encode(segment));
        }
        if path.is_empty() {
            path.push('/');
        }
        path
    }

    /// Sends a signed request for `key`.
    fn send(
        &self,
        method: &str,
        key: &[String],
        query: &[(String, String)],
        extra: &[(&str, String)],
        body: Option<Vec<u8>>,
    ) -> Result<reqwest::blocking::Response> {
        let body = body.unwrap_or_default();
        let hash = sigv4::sha256_hex(&body);
        let now = chrono::Utc::now();
        let path = self.path(key);
        let mut headers = vec![
            ("host".to_owned(), self.host.clone()),
            ("x-amz-content-sha256".to_owned(), hash.clone()),
            (
                "x-amz-date".to_owned(),
                now.format("%Y%m%dT%H%M%SZ").to_string(),
            ),
        ];
        headers.extend(extra.iter().map(|(k, v)| ((*k).to_owned(), v.clone())));
        let authorization = self.signer().authorization(
            &sigv4::Request {
                method,
                path: &path,
                query,
                headers: &headers,
                payload_hash: &hash,
            },
            now,
        );
        let query = sigv4::query_string(query);
        let address = if query.is_empty() {
            format!("{}://{}{path}", self.scheme, self.host)
        } else {
            format!("{}://{}{path}?{query}", self.scheme, self.host)
        };
        let url = url::Url::parse(&address)
            .with_context(|| t!("manage-outgoing-cloud-the-address-isnt-valid"))?;
        let mut request = self
            .http
            .request(reqwest::Method::from_bytes(method.as_bytes())?, url)
            .header("Authorization", authorization);
        for (k, v) in headers.iter().filter(|(k, _)| k != "host") {
            request = request.header(k.as_str(), v.as_str());
        }
        Ok(request.body(body).send()?)
    }

    /// The response, if it says it worked; else why not.
    fn ok(&self, response: reqwest::blocking::Response) -> Result<reqwest::blocking::Response> {
        if response.status().is_success() {
            Ok(response)
        } else {
            Err(self.refused(response))
        }
    }

    /// What a refusal says, from its status and S3's error document.
    fn refused(&self, response: reqwest::blocking::Response) -> anyhow::Error {
        let status = response.status().as_u16();
        let region = response
            .headers()
            .get("x-amz-bucket-region")
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        let text = answer_text(response).unwrap_or_default();
        let error = S3Error::parse(&text).unwrap_or_default();
        self.explain(status, error, region)
    }

    fn explain(&self, status: u16, error: S3Error, region: Option<String>) -> anyhow::Error {
        let region = region
            .or(error.region.clone())
            .filter(|r| valid_region(r) && *r != self.region);
        let wrong_region = || match &region {
            Some(r) => anyhow::anyhow!(t!("manage-cloud-s3-wrong-region-named", region = r)),
            None => anyhow::anyhow!(t!("manage-cloud-s3-wrong-region")),
        };
        match error.code.as_str() {
            "InvalidAccessKeyId" | "SignatureDoesNotMatch" | "InvalidToken" => {
                anyhow::anyhow!(t!("manage-cloud-s3-key-refused"))
            }
            "AccessDenied" | "AllAccessDisabled" => {
                anyhow::anyhow!(t!("manage-cloud-s3-access-denied"))
            }
            "NoSuchBucket" => {
                anyhow::anyhow!(t!(
                    "manage-cloud-s3-no-bucket",
                    bucket = self.bucket.as_str()
                ))
            }
            "RequestTimeTooSkewed" => anyhow::anyhow!(t!("manage-cloud-clock-wrong")),
            "PermanentRedirect"
            | "AuthorizationHeaderMalformed"
            | "IllegalLocationConstraintException" => wrong_region(),
            "QuotaExceeded" | "StorageQuotaExceeded" | "InsufficientStorage" => {
                anyhow::anyhow!(t!("manage-outgoing-cloud-full"))
            }
            _ if !error.message.is_empty() => anyhow::anyhow!(t!(
                "manage-outgoing-cloud-server-said",
                message = error.message.as_str()
            )),
            _ => match status {
                301 | 307 => wrong_region(),
                401 | 403 => anyhow::anyhow!(t!("manage-cloud-s3-key-refused")),
                404 => {
                    anyhow::anyhow!(t!(
                        "manage-cloud-s3-no-bucket",
                        bucket = self.bucket.as_str()
                    ))
                }
                507 => anyhow::anyhow!(t!("manage-outgoing-cloud-full")),
                code => anyhow::anyhow!(t!("manage-outgoing-cloud-server-answered", status = code)),
            },
        }
    }

    /// Checks the bucket can be reached with the key.
    pub fn check(&self) -> Result<()> {
        let response = self.send("HEAD", &[], &[], &[], None)?;
        self.ok(response).map(|_| ())
    }

    fn folder(&self) -> Vec<String> {
        self.folder
            .borrow_mut()
            .get_or_insert_with(|| message_folder(&self.folder_setting))
            .clone()
    }

    /// Uploads `local` as `name` and returns its link.
    pub fn share(&self, local: &Path, name: &str) -> Result<String> {
        let upload = Upload::open(local)?;
        self.share_upload(upload, name)
    }

    fn share_upload(&self, upload: Upload, name: &str) -> Result<String> {
        let name = crate::manage::backend::opened::safe_file_name(name);
        let mut key = self.folder();
        key.push(name.clone());
        let described = [
            ("content-disposition", content_disposition(&name)),
            ("content-type", content_type(&name)),
        ];
        if upload.len <= self.part_size as u64 {
            let bytes = upload
                .into_bytes(self.part_size)
                .map_err(|_| anyhow::anyhow!(t!("manage-cloud-file-changed")))?;
            let response = self.send("PUT", &key, &[], &described, Some(bytes))?;
            self.ok(response)?;
        } else {
            self.multipart(upload, &key, &described)?;
        }
        self.link(&key)
    }

    /// Uploads `local` as `name` in `folder` (a backup: no link is made).
    pub fn put(&self, local: &Path, folder: &[String], name: &str) -> Result<()> {
        self.put_upload(Upload::open(local)?, folder, name)
    }

    fn put_upload(&self, upload: Upload, folder: &[String], name: &str) -> Result<()> {
        let mut key = folder.to_vec();
        key.push(crate::manage::backend::opened::safe_file_name(name));
        let described = [("content-type", "application/octet-stream".to_owned())];
        if upload.len <= self.part_size as u64 {
            let bytes = upload
                .into_bytes(self.part_size)
                .map_err(|_| anyhow::anyhow!(t!("manage-cloud-file-changed")))?;
            let response = self.send("PUT", &key, &[], &described, Some(bytes))?;
            self.ok(response)?;
            Ok(())
        } else {
            self.multipart(upload, &key, &described)
        }
    }

    /// The names of the files directly in `folder` (ListObjectsV2, a page
    /// at a time, at most `MAX_LIST_PAGES` of them).
    pub fn list(&self, folder: &[String]) -> Result<Vec<String>> {
        let mut prefix = folder.join("/");
        if !prefix.is_empty() {
            prefix.push('/');
        }
        let mut names = Vec::new();
        let mut token: Option<String> = None;
        for _ in 0..MAX_LIST_PAGES {
            let mut query = vec![
                ("delimiter".to_owned(), sigv4::encode("/")),
                ("list-type".to_owned(), "2".to_owned()),
                ("prefix".to_owned(), sigv4::encode(&prefix)),
            ];
            if let Some(t) = &token {
                query.push(("continuation-token".to_owned(), sigv4::encode(t)));
            }
            let response = self.send("GET", &[], &query, &[], None)?;
            let text = answer_text(self.ok(response)?)?;
            let doc = roxmltree::Document::parse(text.trim())
                .map_err(|_| anyhow::anyhow!(t!("manage-cloud-s3-no-upload")))?;
            for key in doc
                .descendants()
                .filter(|n| n.tag_name().name() == "Contents")
                .filter_map(|n| n.children().find(|c| c.tag_name().name() == "Key"))
                .filter_map(|n| n.text())
            {
                if let Some(name) = key.strip_prefix(prefix.as_str())
                    && !name.is_empty()
                    && !name.contains('/')
                {
                    names.push(name.to_owned());
                }
            }
            let truncated = xml_text(&text, "IsTruncated").is_some_and(|t| t == "true");
            token = xml_text(&text, "NextContinuationToken");
            if !truncated || token.is_none() {
                break;
            }
        }
        Ok(names)
    }

    /// Deletes the file `name` in `folder` (one already gone is no error).
    pub fn delete(&self, folder: &[String], name: &str) -> Result<()> {
        let mut key = folder.to_vec();
        key.push(name.to_owned());
        let response = self.send("DELETE", &key, &[], &[], None)?;
        if response.status().as_u16() == 404 {
            return Ok(());
        }
        self.ok(response).map(|_| ())
    }

    /// Uploads a large file a part at a time; given up, the upload is
    /// aborted so its parts don't stay (and cost).
    fn multipart(
        &self,
        mut upload: Upload,
        key: &[String],
        described: &[(&str, String)],
    ) -> Result<()> {
        // Larger parts where 10,000 wouldn't hold it.
        let needed = upload.len.div_ceil(MAX_PARTS) as usize;
        let part_size = if needed > self.part_size {
            needed.next_multiple_of(1024 * 1024)
        } else {
            self.part_size
        };
        let response = self.send(
            "POST",
            key,
            &[("uploads".into(), String::new())],
            described,
            None,
        )?;
        let text = answer_text(self.ok(response)?)?;
        let id = xml_text(&text, "UploadId").context(t!("manage-cloud-s3-no-upload"))?;
        let id_query = ("uploadId".to_owned(), sigv4::encode(&id));
        let parts = (|| -> Result<Vec<(u32, String)>> {
            let mut parts = Vec::new();
            loop {
                let piece = upload.chunk(part_size)?;
                if piece.is_empty() && !parts.is_empty() {
                    break;
                }
                let number = parts.len() as u32 + 1;
                let last = piece.len() < part_size;
                let response = self.send(
                    "PUT",
                    key,
                    &[("partNumber".into(), number.to_string()), id_query.clone()],
                    &[],
                    Some(piece),
                )?;
                let response = self.ok(response)?;
                let etag = response
                    .headers()
                    .get("etag")
                    .and_then(|v| v.to_str().ok())
                    .context(t!("manage-cloud-s3-no-upload"))?
                    .to_owned();
                parts.push((number, etag));
                ensure!(
                    parts.len() as u64 <= MAX_PARTS,
                    t!("manage-cloud-file-changed")
                );
                if last {
                    break;
                }
            }
            let mut body = String::from("<CompleteMultipartUpload>");
            for (number, etag) in &parts {
                body.push_str(&format!(
                    "<Part><PartNumber>{number}</PartNumber><ETag>{}</ETag></Part>",
                    xml_escape(etag)
                ));
            }
            body.push_str("</CompleteMultipartUpload>");
            let response = self.send(
                "POST",
                key,
                std::slice::from_ref(&id_query),
                &[("content-type", "application/xml".into())],
                Some(body.into_bytes()),
            )?;
            let status = response.status().as_u16();
            let response = self.ok(response)?;
            // Completing can fail after a 200: the error is in the body.
            let text = answer_text(response)?;
            if let Some(error) = S3Error::parse(&text) {
                return Err(self.explain(status, error, None));
            }
            Ok(parts)
        })();
        if parts.is_err() {
            let _ = self.send("DELETE", key, &[id_query], &[], None);
        }
        parts.map(|_| ())
    }

    /// A link to the object at `key`: under the public address, or signed.
    fn link(&self, key: &[String]) -> Result<String> {
        if let Some(public) = &self.public_url {
            let mut link = public.clone();
            link.path_segments_mut()
                .map_err(|_| anyhow::anyhow!(t!("manage-outgoing-cloud-the-address-isnt-valid")))?
                .pop_if_empty()
                .extend(key);
            return Ok(link.to_string());
        }
        let path = self.path(key);
        let query = self
            .signer()
            .presign(&self.host, &path, self.expires, chrono::Utc::now());
        Ok(format!("{}://{}{path}?{query}", self.scheme, self.host))
    }
}

/// S3's error document: `<Error><Code/><Message/><Region/></Error>`.
#[derive(Debug, Default, PartialEq)]
struct S3Error {
    code: String,
    message: String,
    region: Option<String>,
}

impl S3Error {
    fn parse(text: &str) -> Option<Self> {
        let doc = roxmltree::Document::parse(text.trim()).ok()?;
        let root = doc.root_element();
        if root.tag_name().name() != "Error" {
            return None;
        }
        let child = |name: &str| {
            root.children()
                .find(|n| n.tag_name().name() == name)
                .and_then(|n| n.text())
                .map(|t| t.trim().chars().take(500).collect::<String>())
        };
        Some(Self {
            code: child("Code").unwrap_or_default(),
            message: child("Message").unwrap_or_default(),
            region: child("Region"),
        })
    }
}

/// The text of the first element named `name` in an XML answer.
fn xml_text(text: &str, name: &str) -> Option<String> {
    let doc = roxmltree::Document::parse(text.trim()).ok()?;
    doc.descendants()
        .find(|n| n.tag_name().name() == name)
        .and_then(|n| n.text())
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty())
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Checks the bucket's address before anything is sent: what Settings
/// shows while it is typed.
pub fn validate(storage: &CloudStorage) -> Result<()> {
    if storage.bucket.trim().is_empty() {
        bail!(t!("manage-cloud-s3-needs-bucket"));
    }
    ensure!(
        valid_bucket(storage.bucket.trim()),
        t!("manage-cloud-s3-bucket-isnt-valid")
    );
    let region = storage.region.trim();
    ensure!(
        region.is_empty() || valid_region(&region.to_ascii_lowercase()),
        t!("manage-cloud-s3-region-isnt-valid")
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::manage::outgoing::test_server;

    fn storage(url: &str) -> CloudStorage {
        CloudStorage {
            kind: CloudKind::S3,
            url: url.into(),
            user: "AKIDEXAMPLE".into(),
            bucket: "mail-files".into(),
            folder: "Large".into(),
            expire_days: 3,
            ..CloudStorage::default()
        }
    }

    fn tls() -> native_tls::TlsConnector {
        native_tls::TlsConnector::new().unwrap()
    }

    #[test]
    fn regions_and_addresses_come_from_the_endpoint() {
        assert_eq!(region_for("s3.eu-west-3.amazonaws.com"), "eu-west-3");
        assert_eq!(region_for("s3-us-west-2.amazonaws.com"), "us-west-2");
        assert_eq!(region_for("s3.amazonaws.com"), "us-east-1");
        assert_eq!(
            region_for("s3.dualstack.eu-central-1.amazonaws.com"),
            "us-east-1"
        );
        assert_eq!(region_for("abc.r2.cloudflarestorage.com"), "auto");
        assert_eq!(region_for("s3.eu-central-2.wasabisys.com"), "eu-central-2");
        assert_eq!(region_for("s3.us-west-004.backblazeb2.com"), "us-west-004");
        assert_eq!(region_for("ams3.digitaloceanspaces.com"), "ams3");
        assert_eq!(region_for("minio.example.org"), "us-east-1");
        // AWS: the bucket in the host name; elsewhere in the path.
        let aws = S3::new(&storage("s3.eu-west-3.amazonaws.com"), "secret", tls()).unwrap();
        assert!(aws.virtual_host);
        assert_eq!(aws.host, "mail-files.s3.eu-west-3.amazonaws.com");
        assert_eq!(aws.region, "eu-west-3");
        assert_eq!(
            aws.path(&["a b".into(), "é(1).pdf".into()]),
            "/a%20b/%C3%A9%281%29.pdf"
        );
        let minio = S3::new(
            &storage("https://minio.example.org:9000/gw/"),
            "secret",
            tls(),
        )
        .unwrap();
        assert!(!minio.virtual_host);
        assert_eq!(minio.host, "minio.example.org:9000");
        assert_eq!(minio.path(&["x".into()]), "/gw/mail-files/x");
        assert_eq!(minio.path(&[]), "/gw/mail-files");
        // Dotted buckets stay in the path, where TLS certificates match.
        let dotted = S3::new(
            &CloudStorage {
                bucket: "files.example.org".into(),
                ..storage("s3.amazonaws.com")
            },
            "secret",
            tls(),
        )
        .unwrap();
        assert!(!dotted.virtual_host);
        // Refused before anything is sent.
        for bad in ["a", "../x", "a/b", "with space"] {
            let s = CloudStorage {
                bucket: bad.into(),
                ..storage("s3.amazonaws.com")
            };
            assert!(S3::new(&s, "secret", tls()).is_err(), "{bad}");
            assert!(validate(&s).is_err(), "{bad}");
        }
        assert!(S3::new(&storage("s3.amazonaws.com"), "", tls()).is_err());
        assert!(S3::new(&storage("https://user:pw@s3.amazonaws.com"), "s", tls()).is_err());
        assert!(
            S3::new(
                &CloudStorage {
                    region: "Bad Region!".into(),
                    ..storage("s3.amazonaws.com")
                },
                "s",
                tls()
            )
            .is_err()
        );
    }

    #[test]
    fn small_files_go_in_one_request_with_a_signed_link() {
        let (base, seen) = test_server(|method, _, _| match method {
            "PUT" => ("200 OK".into(), "ETag: \"abc\"\r\n".into(), String::new()),
            "HEAD" => ("200 OK".into(), String::new(), String::new()),
            _ => (
                "405 Method Not Allowed".into(),
                String::new(),
                String::new(),
            ),
        });
        let s3 = S3::new(&storage(&base), "secret", tls()).unwrap();
        s3.check().unwrap();
        let link = s3
            .share_upload(Upload::from_bytes(vec![5u8; 1000]), "report 1.pdf")
            .unwrap();
        let seen = seen.lock().unwrap().clone();
        assert_eq!(seen[0], "HEAD /mail-files 0 aws4");
        assert!(
            seen[1].starts_with("PUT /mail-files/Large/")
                && seen[1].ends_with("/report%201.pdf 1000 aws4"),
            "{seen:?}"
        );
        let host = base.trim_start_matches("http://");
        assert!(
            link.starts_with(&format!("{base}/mail-files/Large/")),
            "{link}"
        );
        assert!(link.contains(
            "/report%201.pdf?X-Amz-Algorithm=AWS4-HMAC-SHA256&X-Amz-Credential=AKIDEXAMPLE%2F"
        ));
        assert!(link.contains("%2Fus-east-1%2Fs3%2Faws4_request&"), "{link}");
        assert!(link.contains("&X-Amz-Expires=259200&"), "3 days: {link}");
        assert!(link.contains("&X-Amz-Signature="), "{link}");
        assert!(!link.contains("secret"));
        assert!(!host.is_empty());
        // With a public address: links under it, which don't end.
        let public = S3::new(
            &CloudStorage {
                public_url: "https://files.example.org/".into(),
                ..storage(&base)
            },
            "secret",
            tls(),
        )
        .unwrap();
        let link = public
            .share_upload(Upload::from_bytes(b"x".to_vec()), "a.txt")
            .unwrap();
        assert!(link.starts_with("https://files.example.org/Large/") && link.ends_with("/a.txt"));
    }

    #[test]
    fn large_files_go_in_parts_and_failures_are_aborted() {
        let (base, seen) = test_server(|method, path, _| {
            if method == "POST" && path.ends_with("?uploads=") {
                return (
                    "200 OK".into(),
                    String::new(),
                    "<?xml version=\"1.0\"?><InitiateMultipartUploadResult><Bucket>mail-files</Bucket><UploadId>up/1+x</UploadId></InitiateMultipartUploadResult>".into(),
                );
            }
            match method {
                "PUT" => ("200 OK".into(), "ETag: \"e\"\r\n".into(), String::new()),
                "POST" => (
                    "200 OK".into(),
                    String::new(),
                    "<CompleteMultipartUploadResult><ETag>\"all\"</ETag></CompleteMultipartUploadResult>".into(),
                ),
                _ => ("204 No Content".into(), String::new(), String::new()),
            }
        });
        let mut s3 = S3::new(&storage(&base), "secret", tls()).unwrap();
        s3.part_size = 4;
        s3.share_upload(Upload::from_bytes(b"0123456789".to_vec()), "big.bin")
            .unwrap();
        let seen = seen.lock().unwrap().clone();
        assert!(
            seen[0].starts_with("POST /mail-files/Large/")
                && seen[0].contains("/big.bin?uploads= 0 aws4"),
            "{seen:?}"
        );
        assert!(
            seen[1].contains("/big.bin?partNumber=1&uploadId=up%2F1%2Bx 4 aws4"),
            "{seen:?}"
        );
        assert!(
            seen[2].contains("?partNumber=2&uploadId=up%2F1%2Bx 4 aws4"),
            "{seen:?}"
        );
        assert!(
            seen[3].contains("?partNumber=3&uploadId=up%2F1%2Bx 2 aws4"),
            "{seen:?}"
        );
        assert!(
            seen[4].starts_with("POST ") && seen[4].contains("?uploadId=up%2F1%2Bx "),
            "{seen:?}"
        );
        assert_eq!(seen.len(), 5);

        // Completing fails inside a 200: aborted, and S3's reason said.
        let (base, seen) = test_server(|method, path, _| {
            if method == "POST" && path.ends_with("?uploads=") {
                return (
                    "200 OK".into(),
                    String::new(),
                    "<InitiateMultipartUploadResult><UploadId>u2</UploadId></InitiateMultipartUploadResult>".into(),
                );
            }
            match method {
                "PUT" => ("200 OK".into(), "ETag: \"e\"\r\n".into(), String::new()),
                "POST" => (
                    "200 OK".into(),
                    String::new(),
                    "<Error><Code>InternalError</Code><Message>We encountered an internal error.</Message></Error>".into(),
                ),
                _ => ("204 No Content".into(), String::new(), String::new()),
            }
        });
        let mut s3 = S3::new(&storage(&base), "secret", tls()).unwrap();
        s3.part_size = 8;
        let e = s3
            .share_upload(Upload::from_bytes(vec![1u8; 9]), "big.bin")
            .unwrap_err();
        assert!(
            format!("{e:#}").contains("We encountered an internal error."),
            "{e:#}"
        );
        let seen = seen.lock().unwrap().clone();
        assert!(
            seen.last().unwrap().starts_with("DELETE ")
                && seen.last().unwrap().contains("?uploadId=u2 "),
            "{seen:?}"
        );
    }

    /// Backups go under their own names in the folder given, are listed
    /// a page at a time, and old ones deleted.
    #[test]
    fn backups_are_put_listed_and_deleted() {
        let (base, seen) = test_server(|method, path, _| {
            match method {
            "GET" if !path.contains("continuation-token") => (
                "200 OK".into(),
                String::new(),
                "<ListBucketResult><IsTruncated>true</IsTruncated><Contents><Key>Large/Backups/a.picacho-backup</Key></Contents><Contents><Key>Large/Backups/sub/x</Key></Contents><NextContinuationToken>t/1</NextContinuationToken></ListBucketResult>".into(),
            ),
            "GET" => (
                "200 OK".into(),
                String::new(),
                "<ListBucketResult><IsTruncated>false</IsTruncated><Contents><Key>Large/Backups/b c.picacho-backup</Key></Contents></ListBucketResult>".into(),
            ),
            "DELETE" if path.contains("gone") => {
                ("404 Not Found".into(), String::new(), String::new())
            }
            _ => ("200 OK".into(), "ETag: \"e\"\r\n".into(), String::new()),
        }
        });
        let s3 = S3::new(&storage(&base), "secret", tls()).unwrap();
        let folder = crate::manage::cloud::backup_folder("Large");
        s3.put_upload(
            Upload::from_bytes(vec![1u8; 10]),
            &folder,
            "a b.picacho-backup",
        )
        .unwrap();
        assert_eq!(
            s3.list(&folder).unwrap(),
            ["a.picacho-backup", "b c.picacho-backup"]
        );
        s3.delete(&folder, "a.picacho-backup").unwrap();
        s3.delete(&folder, "gone").unwrap();
        let seen = seen.lock().unwrap().clone();
        assert_eq!(
            seen[0],
            "PUT /mail-files/Large/Backups/a%20b.picacho-backup 10 aws4"
        );
        assert_eq!(
            seen[1],
            "GET /mail-files?delimiter=%2F&list-type=2&prefix=Large%2FBackups%2F 0 aws4"
        );
        assert!(seen[2].contains("?continuation-token=t%2F1&"), "{seen:?}");
        assert_eq!(
            seen[3],
            "DELETE /mail-files/Large/Backups/a.picacho-backup 0 aws4"
        );
    }

    #[test]
    fn refusals_say_why() {
        let (base, _) = test_server(|method, path, _| match (method, path) {
            ("HEAD", _) => (
                "301 Moved Permanently".into(),
                "x-amz-bucket-region: eu-north-1\r\n".into(),
                String::new(),
            ),
            (_, p) if p.contains("denied") => (
                "403 Forbidden".into(),
                String::new(),
                "<Error><Code>AccessDenied</Code><Message>Access Denied</Message></Error>".into(),
            ),
            (_, p) if p.contains("skew") => (
                "403 Forbidden".into(),
                String::new(),
                "<Error><Code>RequestTimeTooSkewed</Code><Message>x</Message></Error>".into(),
            ),
            _ => (
                "403 Forbidden".into(),
                String::new(),
                "<Error><Code>SignatureDoesNotMatch</Code><Message>x</Message></Error>".into(),
            ),
        });
        let s3 = S3::new(&storage(&base), "secret", tls()).unwrap();
        let e = format!("{:#}", s3.check().unwrap_err());
        assert!(e.contains("eu-north-1"), "{e}");
        let share = |name: &str| {
            format!(
                "{:#}",
                s3.share_upload(Upload::from_bytes(b"x".to_vec()), name)
                    .unwrap_err()
            )
        };
        assert_eq!(share("denied.txt"), t!("manage-cloud-s3-access-denied"));
        assert_eq!(share("skew.txt"), t!("manage-cloud-clock-wrong"));
        assert_eq!(share("a.txt"), t!("manage-cloud-s3-key-refused"));
        assert_eq!(
            S3Error::parse(
                "<?xml version=\"1.0\"?>\n<Error><Code>NoSuchBucket</Code><Region>x</Region></Error>"
            ),
            Some(S3Error {
                code: "NoSuchBucket".into(),
                message: String::new(),
                region: Some("x".into())
            })
        );
        assert_eq!(S3Error::parse("<Result/>"), None);
        assert_eq!(S3Error::parse("not xml"), None);
    }
}
