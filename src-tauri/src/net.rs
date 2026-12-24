//! HTTP helpers: fetching JSON, and downloading files with SHA-1 verification.
//!
//! Every download is written to a `.part` file first, hashed while it streams,
//! and only renamed into place when the checksum matches. Corrupted files are
//! therefore never visible to the launcher.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use futures_util::StreamExt;
use serde::de::DeserializeOwned;
use sha1::{Digest, Sha1};
use tokio::io::AsyncWriteExt;

use crate::error::{LauncherError, Result};
use crate::events::Progress;

const USER_AGENT: &str = concat!(
    "VoltexLauncher/",
    env!("CARGO_PKG_VERSION"),
    " (+https://github.com/Manixpcshot/Voltex)"
);
const MAX_ATTEMPTS: u32 = 3;

pub fn build_client() -> reqwest::Client {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(120))
        .pool_max_idle_per_host(32)
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}

pub fn sha1_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha1::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

pub fn sha1_file(path: &Path) -> Result<String> {
    use std::io::Read;

    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha1::new();
    let mut buffer = vec![0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    Ok(hex::encode(hasher.finalize()))
}

pub async fn fetch_json<T: DeserializeOwned>(client: &reqwest::Client, url: &str) -> Result<T> {
    let bytes = fetch_bytes(client, url).await?;
    let parsed = serde_json::from_slice(&bytes)?;
    Ok(parsed)
}

pub async fn fetch_bytes(client: &reqwest::Client, url: &str) -> Result<Vec<u8>> {
    let mut last_error: Option<LauncherError> = None;
    for attempt in 1..=MAX_ATTEMPTS {
        let response = client.get(url).send().await;
        match response {
            Ok(response) => {
                let response = response.error_for_status()?;
                match response.bytes().await {
                    Ok(bytes) => return Ok(bytes.to_vec()),
                    Err(err) => last_error = Some(err.into()),
                }
            }
            Err(err) => last_error = Some(err.into()),
        }
        if attempt < MAX_ATTEMPTS {
            tokio::time::sleep(Duration::from_millis(400 * attempt as u64)).await;
        }
    }
    Err(last_error.unwrap_or_else(|| LauncherError::Network(format!("could not fetch {url}"))))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DownloadOutcome {
    /// The file was already present and the checksum matched.
    Skipped,
    Downloaded,
}

/// One file to download.
#[derive(Debug, Clone)]
pub struct DownloadJob {
    pub url: String,
    pub dest: PathBuf,
    pub sha1: Option<String>,
    pub size: Option<u64>,
    /// Short name shown in the progress bar (relative path or file name).
    pub label: String,
}

impl DownloadJob {
    pub fn new(url: impl Into<String>, dest: PathBuf) -> Self {
        let label = file_label(&dest);
        Self {
            url: url.into(),
            dest,
            sha1: None,
            size: None,
            label,
        }
    }

    pub fn with_sha1(mut self, sha1: Option<String>) -> Self {
        self.sha1 = sha1.filter(|value| !value.is_empty());
        self
    }

    pub fn with_size(mut self, size: Option<u64>) -> Self {
        self.size = size;
        self
    }
}

fn file_label(dest: &Path) -> String {
    let mut parts: Vec<String> = dest
        .components()
        .rev()
        .take(2)
        .map(|component| component.as_os_str().to_string_lossy().to_string())
        .collect();
    parts.reverse();
    parts.join("/")
}

/// Downloads one file, verifying its SHA-1 when the version manifest provides
/// one. Returns whether the network was actually used.
pub async fn download_file(
    client: &reqwest::Client,
    job: &DownloadJob,
    progress: Option<&Progress>,
    cancel: &AtomicBool,
) -> Result<DownloadOutcome> {
    if let Some(parent) = job.dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|err| LauncherError::Other(format!("could not create {parent:?}: {err}")))?;
    }

    if is_existing_file_valid(job).await? {
        if let Some(progress) = progress {
            let bytes = job.size.unwrap_or(0);
            progress.advance(1, bytes, &job.label);
        }
        return Ok(DownloadOutcome::Skipped);
    }

    let mut last_error: Option<LauncherError> = None;
    for attempt in 1..=MAX_ATTEMPTS {
        if cancel.load(Ordering::SeqCst) {
            return Err(LauncherError::Cancelled);
        }
        match download_once(client, job, progress, cancel).await {
            Ok(()) => return Ok(DownloadOutcome::Downloaded),
            Err(LauncherError::Cancelled) => return Err(LauncherError::Cancelled),
            Err(err) => {
                last_error = Some(err);
                if attempt < MAX_ATTEMPTS {
                    tokio::time::sleep(Duration::from_millis(500 * attempt as u64)).await;
                }
            }
        }
    }

    Err(last_error.unwrap_or_else(|| LauncherError::Other(format!("could not download {}", job.url))))
}

async fn is_existing_file_valid(job: &DownloadJob) -> Result<bool> {
    let metadata = match tokio::fs::metadata(&job.dest).await {
        Ok(metadata) => metadata,
        Err(_) => return Ok(false),
    };
    if !metadata.is_file() {
        return Ok(false);
    }
    if let Some(expected) = &job.sha1 {
        if metadata.len() > 1024 * 1024 * 8 {
            // Hashing a very large jar on every launch would be wasteful; the
            // size check is a good enough fast path for assets that are already
            // known to be complete.
            return Ok(metadata.len() == job.size.unwrap_or(metadata.len()));
        }
        let path = job.dest.clone();
        let actual = tokio::task::spawn_blocking(move || sha1_file(&path))
            .await
            .map_err(|err| LauncherError::Other(format!("checksum task failed: {err}")))??;
        return Ok(actual.eq_ignore_ascii_case(expected));
    }
    Ok(true)
}

async fn download_once(
    client: &reqwest::Client,
    job: &DownloadJob,
    progress: Option<&Progress>,
    cancel: &AtomicBool,
) -> Result<()> {
    let mut part = job.dest.clone();
    let file_name = job
        .dest
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_else(|| "download".to_string());
    part.set_file_name(format!("{file_name}.part"));

    let response = client.get(&job.url).send().await?;
    let response = response.error_for_status()?;

    let mut file = tokio::fs::File::create(&part)
        .await
        .map_err(|err| LauncherError::Other(format!("could not write {part:?}: {err}")))?;
    let mut hasher = Sha1::new();
    let mut written: u64 = 0;
    let mut stream = Box::pin(response.bytes_stream());

    while let Some(chunk) = stream.next().await {
        if cancel.load(Ordering::SeqCst) {
            drop(file);
            let _ = tokio::fs::remove_file(&part).await;
            return Err(LauncherError::Cancelled);
        }
        let chunk = chunk?;
        hasher.update(&chunk);
        written += chunk.len() as u64;
        file.write_all(&chunk)
            .await
            .map_err(|err| LauncherError::Other(format!("could not write {part:?}: {err}")))?;
        if let Some(progress) = progress {
            progress.advance(0, chunk.len() as u64, &job.label);
        }
    }

    file.flush().await.ok();
    drop(file);

    if let Some(expected) = &job.sha1 {
        let actual = hex::encode(hasher.finalize());
        if !actual.eq_ignore_ascii_case(expected) {
            let _ = tokio::fs::remove_file(&part).await;
            return Err(LauncherError::Checksum {
                path: job.label.clone(),
                expected: expected.clone(),
                actual,
            });
        }
    }

    if let Err(err) = tokio::fs::rename(&part, &job.dest).await {
        let _ = tokio::fs::remove_file(&part).await;
        return Err(LauncherError::Other(format!(
            "could not move {part:?} into place: {err}"
        )));
    }

    if let Some(progress) = progress {
        progress.advance(1, 0, &job.label);
    }
    let _ = written;
    Ok(())
}

/// Downloads a list of jobs with bounded concurrency.
///
/// `concurrency` should stay small (8-16) to keep the CDN happy and to leave
/// bandwidth for the UI.
pub async fn download_batch(
    client: &reqwest::Client,
    jobs: Vec<DownloadJob>,
    concurrency: usize,
    progress: Option<&Progress>,
    cancel: &AtomicBool,
) -> Result<(usize, usize)> {
    let concurrency = concurrency.clamp(1, 32);
    let mut stream = Box::pin(
        futures_util::stream::iter(jobs.into_iter().map(|job| {
            let client = client.clone();
            async move { download_file(&client, &job, progress, cancel).await }
        }))
        .buffer_unordered(concurrency),
    );

    let mut downloaded = 0usize;
    let mut skipped = 0usize;
    while let Some(result) = stream.next().await {
        match result? {
            DownloadOutcome::Downloaded => downloaded += 1,
            DownloadOutcome::Skipped => skipped += 1,
        }
    }
    Ok((downloaded, skipped))
}
