//! SFTP backend: one SSH connection carrying two SFTP channels.
//!
//! * The **browse** channel serves directory listings and small file
//!   operations (mkdir, rename, delete), so the remote pane stays usable
//!   while a large transfer runs.
//! * The **transfer** channel is owned by a dedicated worker task that
//!   processes a queue of transfer batches one after another.
//!
//! A batch is created from the user's selection (any mix of files and
//! folders). The worker first scans it recursively into a flat list of
//! directory and file jobs, publishes that list as the transfer queue,
//! then streams each file in chunks with throttled progress events. A
//! failing file is recorded and the batch keeps going; "apply to all"
//! conflict answers last for the whole batch; and a batch can be cancelled
//! at any point through [`TransferControl`].

use russh_sftp::client::SftpSession;
use russh_sftp::protocol::{FileAttributes, OpenFlags};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use zeroize::Zeroizing;

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use crate::app::SshEvent;
use crate::error::AppError;
use crate::models::connection::ConnectionProfile;
use crate::models::options::SessionOptions;
use crate::ssh::session::establish_session;

/// Size of each read/write chunk while streaming a file.
const CHUNK_SIZE: usize = 256 * 1024;
/// Minimum time between two progress events for the same file.
const PROGRESS_INTERVAL: Duration = Duration::from_millis(120);
/// Directory depth limit, a last-resort guard against link loops.
const MAX_DEPTH: usize = 128;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferDirection {
    Upload,
    Download,
}

impl TransferDirection {
    pub fn as_str(self) -> &'static str {
        match self {
            TransferDirection::Upload => "upload",
            TransferDirection::Download => "download",
        }
    }
}

/// One selected entry of a batch. Both paths are exact destinations:
/// uploading `/home/me/photos` to `/srv/photos` creates `/srv/photos`.
#[derive(Debug, Clone)]
pub struct TransferItem {
    pub local: PathBuf,
    pub remote: String,
}

#[derive(Debug)]
pub enum SftpCommand {
    ListDir(String),
    Transfer {
        batch_id: u64,
        direction: TransferDirection,
        items: Vec<TransferItem>,
    },
    MkDir(String),
    Remove(Vec<String>),
    Rename { from: String, to: String },
    Disconnect,
}

/// Shared between the UI bridge and the transfer worker so that cancelling
/// takes effect immediately, without waiting behind queued commands.
#[derive(Debug, Default)]
pub struct TransferControl {
    next_batch: AtomicU64,
    cancel_below: AtomicU64,
}

impl TransferControl {
    pub fn new_batch_id(&self) -> u64 {
        self.next_batch.fetch_add(1, Ordering::SeqCst)
    }

    /// Cancel the running batch and every batch queued so far.
    pub fn cancel_all(&self) {
        let next = self.next_batch.load(Ordering::SeqCst);
        self.cancel_below.fetch_max(next, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self, batch_id: u64) -> bool {
        batch_id < self.cancel_below.load(Ordering::SeqCst)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SftpConflictDecision {
    Skip,
    Overwrite,
    OverwriteIfNewer,
    Cancel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SftpConflictResponse {
    pub decision: SftpConflictDecision,
    pub apply_to_all: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogLevel {
    Info,
    Success,
    Warning,
    Error,
}

impl LogLevel {
    pub fn as_str(self) -> &'static str {
        match self {
            LogLevel::Info => "info",
            LogLevel::Success => "success",
            LogLevel::Warning => "warning",
            LogLevel::Error => "error",
        }
    }
}

#[derive(Debug, Clone)]
pub struct QueuedFile {
    pub local: String,
    pub remote: String,
    pub size: u64,
}

#[derive(Debug, Clone)]
pub enum FileOutcome {
    Done,
    Skipped(String),
    Failed(String),
    Cancelled,
}

#[derive(Debug, Clone)]
pub enum SftpEvent {
    Connected {
        home: String,
    },
    DirListing {
        path: String,
        entries: Vec<SftpEntry>,
    },
    ListFailed {
        path: String,
        message: String,
    },
    Log {
        level: LogLevel,
        message: String,
    },
    /// A browse-channel operation (mkdir/rename/remove) finished.
    OpDone {
        op: &'static str,
    },
    BatchQueued {
        batch_id: u64,
        direction: TransferDirection,
        files: Vec<QueuedFile>,
        total_bytes: u64,
    },
    FileStarted {
        batch_id: u64,
        index: usize,
    },
    Progress {
        batch_id: u64,
        index: usize,
        bytes: u64,
        total: u64,
        batch_bytes: u64,
        batch_total: u64,
    },
    FileFinished {
        batch_id: u64,
        index: usize,
        outcome: FileOutcome,
    },
    BatchFinished {
        batch_id: u64,
        direction: TransferDirection,
        succeeded: usize,
        failed: usize,
        skipped: usize,
        cancelled: bool,
        bytes: u64,
        elapsed_ms: u64,
    },
    TransferConflict {
        direction: TransferDirection,
        source: String,
        target: String,
        source_size: u64,
        source_mtime: Option<u64>,
        target_size: u64,
        target_mtime: Option<u64>,
        response_tx: async_channel::Sender<SftpConflictResponse>,
    },
    Error(String),
    Disconnected,
}

#[derive(Debug, Clone)]
pub struct SftpEntry {
    pub name: String,
    pub is_dir: bool,
    pub is_link: bool,
    pub size: u64,
    pub modified: Option<u64>,
    pub permissions: String,
    pub owner: String,
}

/// Handle returned to the UI bridge.
pub struct SftpHandle {
    pub cmd_tx: async_channel::Sender<SftpCommand>,
    pub control: Arc<TransferControl>,
}

/// Spawn an SFTP session task.
pub fn spawn_sftp_session(
    profile: ConnectionProfile,
    options: SessionOptions,
    password: Option<Zeroizing<String>>,
    key_passphrase: Option<Zeroizing<String>>,
    ssh_event_tx: async_channel::Sender<SshEvent>,
    event_tx: async_channel::Sender<SftpEvent>,
) -> SftpHandle {
    // Unbounded: a large multi-selection must never be silently dropped.
    let (cmd_tx, cmd_rx) = async_channel::unbounded::<SftpCommand>();
    let control = Arc::new(TransferControl::default());

    let rt = crate::runtime();
    let task_control = control.clone();
    rt.spawn(async move {
        if let Err(e) = run_sftp_session(
            profile,
            options,
            password,
            key_passphrase,
            ssh_event_tx,
            event_tx.clone(),
            cmd_rx,
            task_control,
        )
        .await
        {
            let _ = event_tx.send(SftpEvent::Error(e.to_string())).await;
            let _ = event_tx.send(SftpEvent::Disconnected).await;
        }
    });

    SftpHandle { cmd_tx, control }
}

async fn open_sftp_channel(
    handle: &russh::client::Handle<crate::ssh::handler::ClientHandler>,
) -> Result<SftpSession, AppError> {
    let channel = handle
        .channel_open_session()
        .await
        .map_err(|e| AppError::Connection(format!("Failed to open channel: {e}")))?;
    channel
        .request_subsystem(true, "sftp")
        .await
        .map_err(|e| AppError::Connection(format!("Failed to request SFTP subsystem: {e}")))?;
    SftpSession::new(channel.into_stream())
        .await
        .map_err(|e| AppError::Connection(format!("Failed to initialize SFTP session: {e}")))
}

async fn run_sftp_session(
    profile: ConnectionProfile,
    options: SessionOptions,
    password: Option<Zeroizing<String>>,
    key_passphrase: Option<Zeroizing<String>>,
    ssh_event_tx: async_channel::Sender<SshEvent>,
    event_tx: async_channel::Sender<SftpEvent>,
    cmd_rx: async_channel::Receiver<SftpCommand>,
    control: Arc<TransferControl>,
) -> Result<(), AppError> {
    let _ = event_tx
        .send(SftpEvent::Log {
            level: LogLevel::Info,
            message: format!(
                "Connecting to {}@{}:{}...",
                profile.username, profile.hostname, profile.port
            ),
        })
        .await;

    // Forwarding only makes sense for interactive shells.
    let mut options = options;
    options.forwarding = Default::default();
    let session_connection = establish_session(
        &profile,
        &options,
        password.as_ref(),
        key_passphrase.as_ref(),
        ssh_event_tx,
    )
    .await?;
    let _cloudflared = session_connection.cloudflared;
    let handle = session_connection.handle;

    let browse = Arc::new(open_sftp_channel(&handle).await?);

    // Transfers get their own channel so browsing stays responsive. Some
    // servers cap sessions per connection; then both share one channel.
    let transfer_sftp = match open_sftp_channel(&handle).await {
        Ok(s) => Arc::new(s),
        Err(e) => {
            log::warn!("Second SFTP channel unavailable, sharing one: {e}");
            log_event(
                &event_tx,
                LogLevel::Warning,
                "Server allows only one SFTP channel; browsing will wait while transfers run.".into(),
            )
            .await;
            browse.clone()
        }
    };

    let home = browse
        .canonicalize(".")
        .await
        .unwrap_or_else(|_| ".".to_string());

    let _ = event_tx
        .send(SftpEvent::Log {
            level: LogLevel::Success,
            message: format!("Connected. Remote home is {home}"),
        })
        .await;
    let _ = event_tx.send(SftpEvent::Connected { home }).await;

    // Transfer worker
    let (job_tx, job_rx) = async_channel::unbounded::<(u64, TransferDirection, Vec<TransferItem>)>();
    let worker_events = event_tx.clone();
    let worker_control = control.clone();
    let worker = tokio::spawn(async move {
        while let Ok((batch_id, direction, items)) = job_rx.recv().await {
            run_batch(
                &transfer_sftp,
                &worker_events,
                &worker_control,
                batch_id,
                direction,
                items,
            )
            .await;
        }
    });

    while let Ok(cmd) = cmd_rx.recv().await {
        match cmd {
            SftpCommand::ListDir(path) => list_dir(&browse, &event_tx, path).await,
            SftpCommand::Transfer {
                batch_id,
                direction,
                items,
            } => {
                let _ = job_tx.send((batch_id, direction, items)).await;
            }
            SftpCommand::MkDir(path) => {
                match browse.create_dir(&path).await {
                    Ok(()) => log_event(&event_tx, LogLevel::Success, format!("Created directory {path}")).await,
                    Err(e) => {
                        let _ = event_tx
                            .send(SftpEvent::Error(format!("Failed to create directory {path}: {e}")))
                            .await;
                    }
                }
                let _ = event_tx.send(SftpEvent::OpDone { op: "mkdir" }).await;
            }
            SftpCommand::Remove(paths) => {
                for path in paths {
                    match remove_remote_recursive(&browse, &path).await {
                        Ok(()) => log_event(&event_tx, LogLevel::Info, format!("Deleted {path}")).await,
                        Err(msg) => {
                            let _ = event_tx.send(SftpEvent::Error(msg)).await;
                        }
                    }
                }
                let _ = event_tx.send(SftpEvent::OpDone { op: "remove" }).await;
            }
            SftpCommand::Rename { from, to } => {
                match browse.rename(&from, &to).await {
                    Ok(()) => log_event(&event_tx, LogLevel::Info, format!("Renamed {from} to {to}")).await,
                    Err(e) => {
                        let _ = event_tx
                            .send(SftpEvent::Error(format!("Failed to rename {from} to {to}: {e}")))
                            .await;
                    }
                }
                let _ = event_tx.send(SftpEvent::OpDone { op: "rename" }).await;
            }
            SftpCommand::Disconnect => break,
        }
    }

    control.cancel_all();
    drop(job_tx);
    worker.abort();
    let _ = event_tx.send(SftpEvent::Disconnected).await;
    Ok(())
}

async fn log_event(event_tx: &async_channel::Sender<SftpEvent>, level: LogLevel, message: String) {
    let _ = event_tx.send(SftpEvent::Log { level, message }).await;
}

// ───────────────────────── Listing ─────────────────────────

fn permission_string(mode: u32, is_dir: bool, is_link: bool) -> String {
    let mut s = String::with_capacity(10);
    s.push(if is_link {
        'l'
    } else if is_dir {
        'd'
    } else {
        '-'
    });
    let bits = [
        (0o400, 'r'),
        (0o200, 'w'),
        (0o100, 'x'),
        (0o040, 'r'),
        (0o020, 'w'),
        (0o010, 'x'),
        (0o004, 'r'),
        (0o002, 'w'),
        (0o001, 'x'),
    ];
    for (bit, ch) in bits {
        s.push(if mode & bit != 0 { ch } else { '-' });
    }
    s
}

async fn list_dir(sftp: &SftpSession, event_tx: &async_channel::Sender<SftpEvent>, path: String) {
    let resolved = match sftp.canonicalize(&path).await {
        Ok(p) => p,
        Err(_) => path.clone(),
    };

    let entries = match sftp.read_dir(&resolved).await {
        Ok(entries) => entries,
        Err(e) => {
            let _ = event_tx
                .send(SftpEvent::ListFailed {
                    path: resolved.clone(),
                    message: format!("Failed to list {resolved}: {e}"),
                })
                .await;
            return;
        }
    };

    let mut listing = Vec::new();
    for entry in entries {
        let name = entry.file_name();
        if name == "." || name == ".." {
            continue;
        }
        let meta = entry.metadata();
        let is_link = meta.is_symlink();
        // readdir reports the link itself; follow it so that links to
        // directories can be opened and transferred as directories.
        let (is_dir, size, mtime) = if is_link {
            match sftp.metadata(join_remote_path(&resolved, &name)).await {
                Ok(target) => (target.is_dir(), target.size.unwrap_or(0), target.mtime),
                Err(_) => (false, meta.size.unwrap_or(0), meta.mtime),
            }
        } else {
            (meta.is_dir(), meta.size.unwrap_or(0), meta.mtime)
        };
        let mode = meta.permissions.unwrap_or(0);
        let owner = match (&meta.user, &meta.group, meta.uid, meta.gid) {
            (Some(u), Some(g), _, _) => format!("{u} {g}"),
            (_, _, Some(u), Some(g)) => format!("{u} {g}"),
            _ => String::new(),
        };
        listing.push(SftpEntry {
            name,
            is_dir,
            is_link,
            size,
            modified: mtime.map(|t| t as u64),
            permissions: permission_string(mode, is_dir, is_link),
            owner,
        });
    }
    listing.sort_by(|a, b| {
        b.is_dir
            .cmp(&a.is_dir)
            .then(a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
    let _ = event_tx
        .send(SftpEvent::DirListing {
            path: resolved,
            entries: listing,
        })
        .await;
}

// ───────────────────────── Path helpers ─────────────────────────

pub fn join_remote_path(base: &str, name: &str) -> String {
    if base == "/" {
        format!("/{name}")
    } else if base.ends_with('/') {
        format!("{base}{name}")
    } else if base.is_empty() {
        name.to_string()
    } else {
        format!("{base}/{name}")
    }
}

/// True when `path` is `dir` itself or lies somewhere below it.
fn remote_is_within(path: &str, dir: &str) -> bool {
    path == dir || path.starts_with(&format!("{}/", dir.trim_end_matches('/')))
}

fn system_time_secs(t: SystemTime) -> Option<u64> {
    t.duration_since(UNIX_EPOCH).ok().map(|d| d.as_secs())
}

// ───────────────────────── Batches ─────────────────────────

#[derive(Debug)]
enum Job {
    Dir {
        local: PathBuf,
        remote: String,
    },
    File {
        local: PathBuf,
        remote: String,
        size: u64,
        mtime: Option<u64>,
        mode: Option<u32>,
        queue_index: usize,
    },
}

struct Batch<'a> {
    sftp: &'a SftpSession,
    events: &'a async_channel::Sender<SftpEvent>,
    control: &'a TransferControl,
    id: u64,
    direction: TransferDirection,
    apply_all: Option<SftpConflictDecision>,
    batch_bytes: u64,
    batch_total: u64,
}

impl Batch<'_> {
    fn cancelled(&self) -> bool {
        self.control.is_cancelled(self.id)
    }

    async fn log(&self, level: LogLevel, message: String) {
        log_event(self.events, level, message).await;
    }

    async fn emit(&self, event: SftpEvent) {
        let _ = self.events.send(event).await;
    }
}

async fn run_batch(
    sftp: &SftpSession,
    events: &async_channel::Sender<SftpEvent>,
    control: &TransferControl,
    batch_id: u64,
    direction: TransferDirection,
    items: Vec<TransferItem>,
) {
    let started = Instant::now();
    let mut batch = Batch {
        sftp,
        events,
        control,
        id: batch_id,
        direction,
        apply_all: None,
        batch_bytes: 0,
        batch_total: 0,
    };

    let verb = match direction {
        TransferDirection::Upload => "upload",
        TransferDirection::Download => "download",
    };
    batch
        .log(
            LogLevel::Info,
            format!("Scanning {} item(s) to {verb}...", items.len()),
        )
        .await;

    // ── Scan phase
    let mut jobs = Vec::new();
    let mut scan_failures = 0usize;
    for item in &items {
        if batch.cancelled() {
            break;
        }
        let result = match direction {
            TransferDirection::Upload => scan_local(&batch, item, &mut jobs).await,
            TransferDirection::Download => scan_remote(&batch, item, &mut jobs).await,
        };
        scan_failures += result;
    }

    let mut files = Vec::new();
    for job in &mut jobs {
        if let Job::File {
            local,
            remote,
            size,
            queue_index,
            ..
        } = job
        {
            *queue_index = files.len();
            files.push(QueuedFile {
                local: local.display().to_string(),
                remote: remote.clone(),
                size: *size,
            });
        }
    }
    batch.batch_total = files.iter().map(|f| f.size).sum();
    let file_count = files.len();

    batch
        .emit(SftpEvent::BatchQueued {
            batch_id,
            direction,
            files,
            total_bytes: batch.batch_total,
        })
        .await;

    // ── Transfer phase
    let mut succeeded = 0usize;
    let mut failed = scan_failures;
    let mut skipped = 0usize;
    // Destination directories that could not be created; everything
    // below them is skipped instead of failing one by one.
    let mut dead_dirs: Vec<String> = Vec::new();

    for job in &jobs {
        let cancelled = batch.cancelled();
        match job {
            Job::Dir { local, remote } => {
                if cancelled {
                    continue;
                }
                let target = match direction {
                    TransferDirection::Upload => remote.clone(),
                    TransferDirection::Download => local.display().to_string(),
                };
                if dead_dirs.iter().any(|d| remote_is_within(&target, d)) {
                    continue;
                }
                let result = match direction {
                    TransferDirection::Upload => ensure_remote_dir(sftp, remote).await,
                    TransferDirection::Download => tokio::fs::create_dir_all(local)
                        .await
                        .map_err(|e| format!("Failed to create local directory {}: {e}", local.display())),
                };
                if let Err(msg) = result {
                    batch.log(LogLevel::Error, msg).await;
                    dead_dirs.push(target);
                }
            }
            Job::File {
                local,
                remote,
                size,
                mtime,
                mode,
                queue_index,
            } => {
                let index = *queue_index;
                if cancelled {
                    batch
                        .emit(SftpEvent::FileFinished {
                            batch_id,
                            index,
                            outcome: FileOutcome::Cancelled,
                        })
                        .await;
                    continue;
                }
                let target = match direction {
                    TransferDirection::Upload => remote.clone(),
                    TransferDirection::Download => local.display().to_string(),
                };
                if dead_dirs.iter().any(|d| remote_is_within(&target, d)) {
                    failed += 1;
                    batch
                        .emit(SftpEvent::FileFinished {
                            batch_id,
                            index,
                            outcome: FileOutcome::Failed(
                                "Destination folder could not be created".into(),
                            ),
                        })
                        .await;
                    continue;
                }

                batch.emit(SftpEvent::FileStarted { batch_id, index }).await;
                let outcome = match direction {
                    TransferDirection::Upload => {
                        upload_file(&mut batch, index, local, remote, *size, *mtime, *mode).await
                    }
                    TransferDirection::Download => {
                        download_file(&mut batch, index, remote, local, *size, *mtime, *mode).await
                    }
                };
                match &outcome {
                    FileOutcome::Done => succeeded += 1,
                    FileOutcome::Skipped(_) => {
                        skipped += 1;
                        batch.batch_bytes += size;
                    }
                    FileOutcome::Failed(msg) => {
                        failed += 1;
                        batch.log(LogLevel::Error, msg.clone()).await;
                    }
                    FileOutcome::Cancelled => {}
                }
                batch
                    .emit(SftpEvent::FileFinished {
                        batch_id,
                        index,
                        outcome,
                    })
                    .await;
            }
        }
    }

    let cancelled = batch.cancelled();
    let elapsed_ms = started.elapsed().as_millis() as u64;
    let summary = format!(
        "{} {} finished: {succeeded} of {file_count} file(s) transferred, {failed} failed, {skipped} skipped",
        if direction == TransferDirection::Upload { "Upload" } else { "Download" },
        if cancelled { "cancelled and" } else { "" },
    )
    .replace("  ", " ");
    let level = if cancelled || failed > 0 {
        LogLevel::Warning
    } else {
        LogLevel::Success
    };
    batch.log(level, summary).await;

    batch
        .emit(SftpEvent::BatchFinished {
            batch_id,
            direction,
            succeeded,
            failed,
            skipped,
            cancelled,
            bytes: batch.batch_bytes,
            elapsed_ms,
        })
        .await;
}

/// Walk a local selection into jobs. Returns the number of entries that
/// could not be read (each is logged).
async fn scan_local(batch: &Batch<'_>, item: &TransferItem, jobs: &mut Vec<Job>) -> usize {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    let mut failures = 0;
    let mut visited: HashSet<(u64, u64)> = HashSet::new();
    // (local path, remote path, depth)
    let mut stack: Vec<(PathBuf, String, usize)> = vec![(item.local.clone(), item.remote.clone(), 0)];

    while let Some((local, remote, depth)) = stack.pop() {
        if batch.cancelled() {
            break;
        }
        // `metadata` follows symlinks, so linked files and folders are
        // transferred as their targets.
        let meta = match tokio::fs::metadata(&local).await {
            Ok(m) => m,
            Err(e) => {
                failures += 1;
                batch
                    .log(LogLevel::Error, format!("Cannot read {}: {e}", local.display()))
                    .await;
                continue;
            }
        };

        if meta.is_dir() {
            if depth > MAX_DEPTH || !visited.insert((meta.dev(), meta.ino())) {
                batch
                    .log(
                        LogLevel::Warning,
                        format!("Skipping {} (directory loop)", local.display()),
                    )
                    .await;
                continue;
            }
            jobs.push(Job::Dir {
                local: local.clone(),
                remote: remote.clone(),
            });

            let mut children = Vec::new();
            match tokio::fs::read_dir(&local).await {
                Ok(mut rd) => loop {
                    match rd.next_entry().await {
                        Ok(Some(entry)) => children.push(entry.file_name()),
                        Ok(None) => break,
                        Err(e) => {
                            failures += 1;
                            batch
                                .log(LogLevel::Error, format!("Error reading {}: {e}", local.display()))
                                .await;
                            break;
                        }
                    }
                },
                Err(e) => {
                    failures += 1;
                    batch
                        .log(LogLevel::Error, format!("Cannot open folder {}: {e}", local.display()))
                        .await;
                    continue;
                }
            }
            // Reverse-sorted so that popping the stack yields A..Z order.
            children.sort();
            for name in children.into_iter().rev() {
                let child_remote = join_remote_path(&remote, &name.to_string_lossy());
                stack.push((local.join(&name), child_remote, depth + 1));
            }
        } else if meta.is_file() {
            jobs.push(Job::File {
                local,
                remote,
                size: meta.len(),
                mtime: meta.modified().ok().and_then(system_time_secs),
                mode: Some(meta.permissions().mode() & 0o777),
                queue_index: 0,
            });
        } else {
            batch
                .log(
                    LogLevel::Warning,
                    format!("Skipping special file {}", local.display()),
                )
                .await;
        }
    }
    failures
}

/// Walk a remote selection into jobs. Returns the number of failures.
async fn scan_remote(batch: &Batch<'_>, item: &TransferItem, jobs: &mut Vec<Job>) -> usize {
    let sftp = batch.sftp;
    let mut failures = 0;
    let mut visited: HashSet<String> = HashSet::new();

    let root_meta = match sftp.metadata(&item.remote).await {
        Ok(m) => m,
        Err(e) => {
            batch
                .log(LogLevel::Error, format!("Cannot read {}: {e}", item.remote))
                .await;
            return 1;
        }
    };

    if !root_meta.is_dir() {
        jobs.push(Job::File {
            local: item.local.clone(),
            remote: item.remote.clone(),
            size: root_meta.size.unwrap_or(0),
            mtime: root_meta.mtime.map(|t| t as u64),
            mode: root_meta.permissions.map(|p| p & 0o777),
            queue_index: 0,
        });
        return 0;
    }

    let mut stack: Vec<(String, PathBuf, usize)> = vec![(item.remote.clone(), item.local.clone(), 0)];
    while let Some((remote, local, depth)) = stack.pop() {
        if batch.cancelled() {
            break;
        }
        let canonical = sftp.canonicalize(&remote).await.unwrap_or_else(|_| remote.clone());
        if depth > MAX_DEPTH || !visited.insert(canonical) {
            batch
                .log(LogLevel::Warning, format!("Skipping {remote} (directory loop)"))
                .await;
            continue;
        }
        jobs.push(Job::Dir {
            local: local.clone(),
            remote: remote.clone(),
        });

        let entries = match sftp.read_dir(&remote).await {
            Ok(e) => e,
            Err(e) => {
                failures += 1;
                batch
                    .log(LogLevel::Error, format!("Cannot open folder {remote}: {e}"))
                    .await;
                continue;
            }
        };

        let mut files = Vec::new();
        let mut dirs = Vec::new();
        for entry in entries {
            let name = entry.file_name();
            if name == "." || name == ".." {
                continue;
            }
            let child_remote = join_remote_path(&remote, &name);
            let child_local = local.join(&name);
            let mut meta = entry.metadata();
            if meta.is_symlink() {
                match sftp.metadata(&child_remote).await {
                    Ok(target) => meta = target,
                    Err(e) => {
                        batch
                            .log(
                                LogLevel::Warning,
                                format!("Skipping broken link {child_remote}: {e}"),
                            )
                            .await;
                        continue;
                    }
                }
            }
            if meta.is_dir() {
                dirs.push((name, child_remote, child_local));
            } else if is_regular_like(&meta) {
                files.push((
                    name,
                    Job::File {
                        local: child_local,
                        remote: child_remote,
                        size: meta.size.unwrap_or(0),
                        mtime: meta.mtime.map(|t| t as u64),
                        mode: meta.permissions.map(|p| p & 0o777),
                        queue_index: 0,
                    },
                ));
            } else {
                batch
                    .log(LogLevel::Warning, format!("Skipping special file {child_remote}"))
                    .await;
            }
        }
        // Files of this folder first, then its subfolders, both A..Z.
        files.sort_by(|a, b| a.0.cmp(&b.0));
        jobs.extend(files.into_iter().map(|(_, job)| job));
        dirs.sort_by(|a, b| b.0.cmp(&a.0));
        for (_, child_remote, child_local) in dirs {
            stack.push((child_remote, child_local, depth + 1));
        }
    }
    failures
}

/// Some servers omit the file-type bits; treat anything that is not a
/// directory, link or special file as a regular file.
fn is_regular_like(meta: &russh_sftp::client::fs::Metadata) -> bool {
    meta.is_regular()
        || (!meta.is_dir()
            && !meta.is_symlink()
            && !meta.is_character()
            && !meta.is_block()
            && !meta.is_fifo())
}

/// Ask the UI what to do with an existing destination file.
async fn resolve_conflict(
    batch: &mut Batch<'_>,
    source: &str,
    target: &str,
    source_size: u64,
    source_mtime: Option<u64>,
    target_size: u64,
    target_mtime: Option<u64>,
) -> SftpConflictDecision {
    let decision = match batch.apply_all {
        Some(d) => d,
        None => {
            let (response_tx, response_rx) = async_channel::bounded(1);
            batch
                .emit(SftpEvent::TransferConflict {
                    direction: batch.direction,
                    source: source.to_string(),
                    target: target.to_string(),
                    source_size,
                    source_mtime,
                    target_size,
                    target_mtime,
                    response_tx,
                })
                .await;
            match response_rx.recv().await {
                Ok(resp) => {
                    if resp.apply_to_all {
                        batch.apply_all = Some(resp.decision);
                    }
                    resp.decision
                }
                Err(_) => SftpConflictDecision::Cancel,
            }
        }
    };

    match decision {
        SftpConflictDecision::OverwriteIfNewer => {
            let newer = match (source_mtime, target_mtime) {
                (Some(s), Some(t)) => s > t,
                _ => true,
            };
            if newer {
                SftpConflictDecision::Overwrite
            } else {
                SftpConflictDecision::Skip
            }
        }
        SftpConflictDecision::Cancel => {
            batch.control.cancel_all();
            SftpConflictDecision::Cancel
        }
        other => other,
    }
}

/// Throttled progress reporting for one file.
struct ProgressTicker {
    last: Instant,
}

impl ProgressTicker {
    fn new() -> Self {
        Self {
            last: Instant::now() - PROGRESS_INTERVAL,
        }
    }

    async fn tick(&mut self, batch: &Batch<'_>, index: usize, bytes: u64, total: u64, force: bool) {
        if !force && self.last.elapsed() < PROGRESS_INTERVAL {
            return;
        }
        self.last = Instant::now();
        batch
            .emit(SftpEvent::Progress {
                batch_id: batch.id,
                index,
                bytes,
                total,
                batch_bytes: batch.batch_bytes,
                batch_total: batch.batch_total,
            })
            .await;
    }
}

async fn upload_file(
    batch: &mut Batch<'_>,
    index: usize,
    local: &Path,
    remote: &str,
    size: u64,
    mtime: Option<u64>,
    mode: Option<u32>,
) -> FileOutcome {
    let sftp = batch.sftp;

    if let Ok(existing) = sftp.metadata(remote).await {
        if existing.is_dir() {
            return FileOutcome::Failed(format!(
                "Cannot upload {}: a folder named {remote} exists",
                local.display()
            ));
        }
        match resolve_conflict(
            batch,
            &local.display().to_string(),
            remote,
            size,
            mtime,
            existing.size.unwrap_or(0),
            existing.mtime.map(|t| t as u64),
        )
        .await
        {
            SftpConflictDecision::Overwrite => {}
            SftpConflictDecision::Cancel => return FileOutcome::Cancelled,
            _ => return FileOutcome::Skipped("Destination exists".into()),
        }
    }

    let mut src = match tokio::fs::File::open(local).await {
        Ok(f) => f,
        Err(e) => return FileOutcome::Failed(format!("Cannot open {}: {e}", local.display())),
    };
    let mut dst = match sftp
        .open_with_flags(
            remote,
            OpenFlags::CREATE | OpenFlags::TRUNCATE | OpenFlags::WRITE,
        )
        .await
    {
        Ok(f) => f,
        Err(e) => return FileOutcome::Failed(format!("Cannot create remote file {remote}: {e}")),
    };

    let mut ticker = ProgressTicker::new();
    let mut buf = vec![0u8; CHUNK_SIZE];
    let mut done = 0u64;
    ticker.tick(batch, index, 0, size, true).await;

    let result: Result<(), String> = async {
        loop {
            if batch.cancelled() {
                return Err(String::new());
            }
            let n = src
                .read(&mut buf)
                .await
                .map_err(|e| format!("Read error on {}: {e}", local.display()))?;
            if n == 0 {
                break;
            }
            dst.write_all(&buf[..n])
                .await
                .map_err(|e| format!("Write error on {remote}: {e}"))?;
            done += n as u64;
            batch.batch_bytes += n as u64;
            ticker.tick(batch, index, done, size, false).await;
        }
        dst.shutdown()
            .await
            .map_err(|e| format!("Failed to finish {remote}: {e}"))
    }
    .await;

    if let Err(msg) = result {
        drop(dst);
        // Do not leave a truncated file behind.
        let _ = sftp.remove_file(remote).await;
        if msg.is_empty() {
            return FileOutcome::Cancelled;
        }
        return FileOutcome::Failed(msg);
    }
    drop(dst);
    ticker.tick(batch, index, done, size, true).await;

    // Preserve timestamp and permission bits (best effort).
    let mut attrs = FileAttributes::empty();
    if let Some(t) = mtime {
        attrs.mtime = Some(t as u32);
        attrs.atime = Some(t as u32);
    }
    attrs.permissions = mode;
    if attrs.mtime.is_some() || attrs.permissions.is_some() {
        let _ = sftp.set_metadata(remote, attrs).await;
    }

    FileOutcome::Done
}

async fn download_file(
    batch: &mut Batch<'_>,
    index: usize,
    remote: &str,
    local: &Path,
    size: u64,
    mtime: Option<u64>,
    mode: Option<u32>,
) -> FileOutcome {
    use std::os::unix::fs::PermissionsExt;
    let sftp = batch.sftp;

    if let Ok(existing) = tokio::fs::metadata(local).await {
        if existing.is_dir() {
            return FileOutcome::Failed(format!(
                "Cannot download {remote}: a folder named {} exists",
                local.display()
            ));
        }
        match resolve_conflict(
            batch,
            remote,
            &local.display().to_string(),
            size,
            mtime,
            existing.len(),
            existing.modified().ok().and_then(system_time_secs),
        )
        .await
        {
            SftpConflictDecision::Overwrite => {}
            SftpConflictDecision::Cancel => return FileOutcome::Cancelled,
            _ => return FileOutcome::Skipped("Destination exists".into()),
        }
    }

    if let Some(parent) = local.parent() {
        if let Err(e) = tokio::fs::create_dir_all(parent).await {
            return FileOutcome::Failed(format!("Cannot create {}: {e}", parent.display()));
        }
    }

    let mut src = match sftp.open(remote).await {
        Ok(f) => f,
        Err(e) => return FileOutcome::Failed(format!("Cannot open remote file {remote}: {e}")),
    };
    let mut dst = match tokio::fs::File::create(local).await {
        Ok(f) => f,
        Err(e) => return FileOutcome::Failed(format!("Cannot create {}: {e}", local.display())),
    };

    let mut ticker = ProgressTicker::new();
    let mut buf = vec![0u8; CHUNK_SIZE];
    let mut done = 0u64;
    ticker.tick(batch, index, 0, size, true).await;

    let result: Result<(), String> = async {
        loop {
            if batch.cancelled() {
                return Err(String::new());
            }
            let n = src
                .read(&mut buf)
                .await
                .map_err(|e| format!("Read error on {remote}: {e}"))?;
            if n == 0 {
                break;
            }
            dst.write_all(&buf[..n])
                .await
                .map_err(|e| format!("Write error on {}: {e}", local.display()))?;
            done += n as u64;
            batch.batch_bytes += n as u64;
            ticker.tick(batch, index, done, size, false).await;
        }
        dst.flush()
            .await
            .map_err(|e| format!("Failed to finish {}: {e}", local.display()))
    }
    .await;

    if let Err(msg) = result {
        drop(dst);
        let _ = tokio::fs::remove_file(local).await;
        if msg.is_empty() {
            return FileOutcome::Cancelled;
        }
        return FileOutcome::Failed(msg);
    }
    ticker.tick(batch, index, done, size, true).await;

    // Preserve timestamp and permission bits (best effort).
    let std_file = dst.into_std().await;
    if let Some(t) = mtime {
        let _ = std_file.set_modified(UNIX_EPOCH + Duration::from_secs(t));
    }
    if let Some(m) = mode {
        let _ = std_file.set_permissions(std::fs::Permissions::from_mode(m));
    }

    FileOutcome::Done
}

/// Make sure `path` exists on the remote as a directory, creating parents.
async fn ensure_remote_dir(sftp: &SftpSession, path: &str) -> Result<(), String> {
    if let Ok(meta) = sftp.metadata(path).await {
        if meta.is_dir() {
            return Ok(());
        }
        return Err(format!(
            "Cannot create folder {path}: a file with that name exists"
        ));
    }

    let normalized = path.trim_end_matches('/');
    let mut current = if normalized.starts_with('/') {
        "/".to_string()
    } else {
        String::new()
    };
    for segment in normalized.split('/').filter(|s| !s.is_empty() && *s != ".") {
        current = join_remote_path(&current, segment);
        match sftp.metadata(&current).await {
            Ok(meta) if meta.is_dir() => continue,
            Ok(_) => {
                return Err(format!(
                    "Cannot create folder {current}: a file with that name exists"
                ))
            }
            Err(_) => sftp
                .create_dir(&current)
                .await
                .map_err(|e| format!("Failed to create folder {current}: {e}"))?,
        }
    }
    Ok(())
}

async fn remove_remote_recursive(sftp: &SftpSession, path: &str) -> Result<(), String> {
    // lstat: a link is removed as a link, never followed.
    let meta = sftp
        .symlink_metadata(path)
        .await
        .map_err(|e| format!("Failed to delete {path}: {e}"))?;
    if !meta.is_dir() {
        return sftp
            .remove_file(path)
            .await
            .map_err(|e| format!("Failed to delete {path}: {e}"));
    }

    let mut stack: Vec<(String, bool)> = vec![(path.to_string(), false)];
    while let Some((current, visited)) = stack.pop() {
        if visited {
            sftp.remove_dir(&current)
                .await
                .map_err(|e| format!("Failed to delete folder {current}: {e}"))?;
            continue;
        }
        stack.push((current.clone(), true));
        let entries = sftp
            .read_dir(&current)
            .await
            .map_err(|e| format!("Failed to list {current}: {e}"))?;
        for entry in entries {
            let name = entry.file_name();
            if name == "." || name == ".." {
                continue;
            }
            let child = join_remote_path(&current, &name);
            if entry.metadata().is_dir() {
                stack.push((child, false));
            } else {
                sftp.remove_file(&child)
                    .await
                    .map_err(|e| format!("Failed to delete {child}: {e}"))?;
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_paths() {
        assert_eq!(join_remote_path("/", "a"), "/a");
        assert_eq!(join_remote_path("/srv/", "a"), "/srv/a");
        assert_eq!(join_remote_path("/srv", "a b"), "/srv/a b");
    }

    #[test]
    fn within() {
        assert!(remote_is_within("/a/b/c", "/a/b"));
        assert!(remote_is_within("/a/b", "/a/b"));
        assert!(!remote_is_within("/a/bc", "/a/b"));
    }

    #[test]
    fn perms() {
        assert_eq!(permission_string(0o755, true, false), "drwxr-xr-x");
        assert_eq!(permission_string(0o644, false, false), "-rw-r--r--");
        assert_eq!(permission_string(0o777, false, true), "lrwxrwxrwx");
    }

    #[test]
    fn cancel_covers_queued_batches() {
        let c = TransferControl::default();
        let a = c.new_batch_id();
        let b = c.new_batch_id();
        c.cancel_all();
        let later = c.new_batch_id();
        assert!(c.is_cancelled(a));
        assert!(c.is_cancelled(b));
        assert!(!c.is_cancelled(later));
    }
}
