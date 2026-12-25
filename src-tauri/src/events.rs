//! Progress + log events pushed from Rust to the web view.
//!
//! The UI never computes progress itself: every number it shows comes from
//! these events (or from a command result).

use std::sync::Mutex;
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

pub const EVENT_PROGRESS: &str = "voltex://progress";
pub const EVENT_LOG: &str = "voltex://log";

/// Minimum delay between two progress events, so a 20k file download does not
/// flood the IPC channel.
const EMIT_INTERVAL: Duration = Duration::from_millis(90);

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProgressPayload {
    /// Machine readable stage id, e.g. `manifest`, `client`, `libraries`.
    pub stage: String,
    /// Human readable stage name, already translated on the Rust side is *not*
    /// done on purpose: the UI maps `stage` to a translation key.
    pub stage_index: u32,
    pub stage_total: u32,
    /// Current file / task being worked on.
    pub label: String,
    pub done: u64,
    pub total: u64,
    pub bytes_done: u64,
    pub overall: f64,
    pub finished: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LogPayload {
    pub level: String,
    pub message: String,
}

#[derive(Debug)]
struct Shared {
    stage: String,
    stage_index: u32,
    stage_total: u32,
    label: String,
    done: u64,
    total: u64,
    bytes_done: u64,
    overall: f64,
    finished: bool,
    last_emit: Instant,
    stage_bytes: u64,
}

/// Emits `voltex://progress` events for a single installation run.
pub struct Progress {
    app: AppHandle,
    shared: Mutex<Shared>,
    interval: Duration,
}

impl Progress {
    pub fn new(app: AppHandle) -> Self {
        Self {
            app,
            shared: Mutex::new(Shared {
                stage: "idle".to_string(),
                stage_index: 0,
                stage_total: 1,
                label: String::new(),
                done: 0,
                total: 0,
                bytes_done: 0,
                overall: 0.0,
                finished: false,
                last_emit: Instant::now() - EMIT_INTERVAL,
                stage_bytes: 0,
            }),
            interval: EMIT_INTERVAL,
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Shared> {
        match self.shared.lock() {
            Ok(guard) => guard,
            Err(poisoned) => poisoned.into_inner(),
        }
    }

    fn payload(shared: &Shared) -> ProgressPayload {
        ProgressPayload {
            stage: shared.stage.clone(),
            stage_index: shared.stage_index,
            stage_total: shared.stage_total,
            label: shared.label.clone(),
            done: shared.done,
            total: shared.total,
            bytes_done: shared.bytes_done,
            overall: shared.overall,
            finished: shared.finished,
        }
    }

    fn emit(&self, payload: ProgressPayload) {
        if let Err(err) = self.app.emit(EVENT_PROGRESS, payload) {
            eprintln!("[voltex] failed to emit progress event: {err}");
        }
    }

    /// Starts a new stage. `items` is the number of files/tasks in the stage,
    /// `stage_total` the number of stages of the whole run.
    pub fn begin_stage(&self, stage: &str, index: u32, stage_total: u32, items: u64, label: &str) {
        let payload = {
            let mut shared = self.lock();
            shared.stage = stage.to_string();
            shared.stage_index = index;
            shared.stage_total = stage_total.max(1);
            shared.done = 0;
            shared.total = items;
            shared.label = label.to_string();
            shared.stage_bytes = 0;
            shared.finished = false;
            shared.overall = progress_of(index, shared.stage_total, 0.0);
            shared.last_emit = Instant::now();
            Self::payload(&shared)
        };
        self.emit(payload);
    }

    pub fn set_total(&self, items: u64) {
        let mut shared = self.lock();
        shared.total = items;
    }

    /// Updates the sub-label and sends it now, so long waits stay visible.
    pub fn set_label(&self, label: impl Into<String>) {
        let payload = {
            let mut shared = self.lock();
            shared.label = label.into();
            Self::payload(&shared)
        };
        self.emit(payload);
    }

    /// Marks `items` files as done and `bytes` of network traffic as received.
    pub fn advance(&self, items: u64, bytes: u64, label: &str) {
        let payload = {
            let mut shared = self.lock();
            shared.done = shared.done.saturating_add(items);
            shared.bytes_done = shared.bytes_done.saturating_add(bytes);
            shared.stage_bytes = shared.stage_bytes.saturating_add(bytes);
            if !label.is_empty() {
                shared.label = label.to_string();
            }
            let force = shared.done >= shared.total && shared.total > 0;
            if !force && shared.last_emit.elapsed() < self.interval {
                return;
            }
            shared.last_emit = Instant::now();
            let ratio = if shared.total == 0 {
                0.0
            } else {
                (shared.done as f64 / shared.total as f64).clamp(0.0, 1.0)
            };
            shared.overall = progress_of(shared.stage_index, shared.stage_total, ratio);
            Self::payload(&shared)
        };
        self.emit(payload);
    }

    /// Reports a stage-local fraction for stages that are not file based.
    pub fn set_fraction(&self, fraction: f64) {
        let payload = {
            let mut shared = self.lock();
            if shared.last_emit.elapsed() < self.interval && fraction < 1.0 {
                return;
            }
            shared.last_emit = Instant::now();
            shared.overall = progress_of(shared.stage_index, shared.stage_total, fraction);
            Self::payload(&shared)
        };
        self.emit(payload);
    }

    /// Total network traffic accumulated by the whole run.
    pub fn bytes_done(&self) -> u64 {
        self.lock().bytes_done
    }

    pub fn finish(&self) {
        let payload = {
            let mut shared = self.lock();
            shared.stage = "done".to_string();
            shared.finished = true;
            shared.overall = 100.0;
            shared.label = String::new();
            shared.last_emit = Instant::now();
            Self::payload(&shared)
        };
        self.emit(payload);
    }
}

fn progress_of(index: u32, total: u32, ratio: f64) -> f64 {
    let total = total.max(1) as f64;
    let done = index as f64 + ratio.clamp(0.0, 1.0);
    (done / total * 100.0).clamp(0.0, 100.0)
}

/// Sends a log line to the UI log console.
pub fn log(app: &AppHandle, level: &str, message: impl Into<String>) {
    let payload = LogPayload {
        level: level.to_string(),
        message: message.into(),
    };
    if let Err(err) = app.emit(EVENT_LOG, payload) {
        eprintln!("[voltex] failed to emit log event: {err}");
    }
}
