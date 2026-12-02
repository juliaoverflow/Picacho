//! Downloads of the optional local AI models. Only the model file is asked
//! for: nothing about the person or their mail is sent.
use anyhow::{Context, Result, ensure};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// The longest wait for the server, and for each part of the file once it
/// is coming (not for the whole file: the summary model is over a gigabyte).
const WAIT: Duration = Duration::from_secs(120);

/// The answer for the file at `url`, checked: HTTPS only (GitHub release
/// assets and Hugging Face redirect to a download host, so redirects are
/// followed, over HTTPS only), a success, and no larger than `max` bytes
/// where the server says how large.
fn get(url: &str, max: u64) -> Result<reqwest::blocking::Response> {
    let client = crate::sync::proxy::http_client()
        .min_tls_version(reqwest::tls::Version::TLS_1_2)
        .connect_timeout(Duration::from_secs(30))
        .timeout(WAIT)
        .https_only(true)
        .redirect(reqwest::redirect::Policy::limited(5))
        .user_agent(concat!("Picacho/", env!("CARGO_PKG_VERSION")))
        .build()?;
    let response = client
        .get(url)
        .send()
        .with_context(|| t!("sync-models-couldnt-reach-the-model-download"))?;
    ensure!(
        response.status().is_success(),
        t!(
            "sync-models-the-model-download-answered",
            status = response.status()
        )
    );
    if let Some(length) = response.content_length() {
        ensure!(
            length <= max,
            t!("sync-models-the-model-download-is-larger-than")
        );
    }
    Ok(response)
}

/// Copies `body` to `out` in pieces, refusing more than `max` bytes, and
/// counting them in `received`; returns the bytes' count and SHA-256.
pub(crate) fn stream(
    body: impl Read,
    out: &mut impl Write,
    max: u64,
    received: &AtomicU64,
) -> Result<(u64, [u8; 32])> {
    let mut body = body.take(max + 1);
    let mut digest = Sha256::new();
    let mut total = 0u64;
    let mut chunk = vec![0u8; 64 * 1024];
    received.store(0, Ordering::Relaxed);
    loop {
        let n = body
            .read(&mut chunk)
            .with_context(|| t!("sync-models-the-model-download-was-interrupted"))?;
        if n == 0 {
            break;
        }
        total += n as u64;
        ensure!(
            total <= max,
            t!("sync-models-the-model-download-is-larger-than")
        );
        digest.update(&chunk[..n]);
        out.write_all(&chunk[..n])?;
        received.store(total, Ordering::Relaxed);
    }
    Ok((total, digest.finalize().into()))
}

/// The file at `url`, refused if it is larger than `max` bytes. `received`
/// counts the bytes as they arrive, for showing progress.
pub fn download(url: &str, max: u64, received: &AtomicU64) -> Result<Vec<u8>> {
    let response = get(url, max)?;
    let mut bytes = Vec::new();
    stream(response, &mut bytes, max, received)?;
    Ok(bytes)
}

/// The file at `url` written to `to` as it arrives, never held in memory
/// (a model of over a gigabyte), refused if it is larger than `max` bytes; its
/// size and SHA-256. `to` is created or emptied first, and left for the
/// caller to check, then keep or delete.
pub fn download_to(
    url: &str,
    max: u64,
    to: &Path,
    received: &AtomicU64,
) -> Result<(u64, [u8; 32])> {
    let response = get(url, max)?;
    let mut file = std::io::BufWriter::new(std::fs::File::create(to)?);
    let streamed = stream(response, &mut file, max, received)?;
    file.into_inner().map_err(|e| e.into_error())?.sync_all()?;
    Ok(streamed)
}

#[cfg(test)]
#[path = "models_tests.rs"]
mod tests;
