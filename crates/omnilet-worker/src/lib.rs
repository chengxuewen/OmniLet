//! Worker host contract (D39 card 1 + D43 P4-D3, Task 4.4).
//!
//! L1 pure-compute runs on a dedicated host thread with a fresh engine created
//! inside that thread through `ScriptEngineFactory`; it never gets host storage
//! or capability access. L2 holds a read-only tree snapshot and emits ordinary
//! `Patch` frames through the dual channels; the main thread remains the sole
//! writer. L3 (HMI internal background threads) is architecture-reserved and
//! intentionally has no code or API in Phase 4.

use omnilet_channel::{DownFrame, StructuredChannel};
use omnilet_jsengine::{ScriptEngineFactory, StorageRequest};
use omnilet_patch::diff_vtree;
use serde_json::Value;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{
    self, Receiver, RecvTimeoutError, SyncSender, TrySendError,
};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use std::time::Duration;

const MESSAGE_QUEUE_BOUND: usize = 16;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WorkerCapability {
    L1Compute,
    L2VtreeDiff,
}

#[derive(Debug, thiserror::Error)]
pub enum WorkerError {
    #[error("WORKER_SPAWN_FAILED: {0}")]
    SpawnFailed(String),
    #[error("WORKER_CAPABILITY_DENIED: {0}")]
    CapabilityDenied(String),
    #[error("WORKER_QUEUE_FULL: bounded worker queue is full")]
    QueueFull,
    #[error("WORKER_SHUTDOWN: worker is shut down")]
    Shutdown,
    #[error("WORKER_EVAL_FAILED: {0}")]
    EvalFailed(String),
    #[error("WORKER_PROTOCOL_ERROR: {0}")]
    Protocol(String),
}

enum WorkerOutput {
    Value(Value),
    Error(WorkerError),
}

pub struct WorkerHandle {
    input: Option<SyncSender<Value>>,
    output: Receiver<WorkerOutput>,
    thread: Option<JoinHandle<()>>,
    closed: Arc<AtomicBool>,
}

impl WorkerHandle {
    pub fn post_message(&self, message: Value) -> Result<(), WorkerError> {
        if self.closed.load(Ordering::SeqCst) {
            return Err(WorkerError::Shutdown);
        }
        let sender = self.input.as_ref().ok_or(WorkerError::Shutdown)?;
        match sender.try_send(message) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(_)) => Err(WorkerError::QueueFull),
            Err(TrySendError::Disconnected(_)) => Err(WorkerError::Shutdown),
        }
    }

    pub fn recv_timeout(&self, timeout: Duration) -> Result<Option<Value>, WorkerError> {
        match self.output.recv_timeout(timeout) {
            Ok(WorkerOutput::Value(value)) => Ok(Some(value)),
            Ok(WorkerOutput::Error(err)) => Err(err),
            Err(RecvTimeoutError::Timeout) => Ok(None),
            Err(RecvTimeoutError::Disconnected) => {
                if self.closed.load(Ordering::SeqCst) {
                    Ok(None)
                } else {
                    Err(WorkerError::SpawnFailed("worker thread terminated".into()))
                }
            }
        }
    }

    pub fn shutdown(&mut self) -> Result<(), WorkerError> {
        self.closed.store(true, Ordering::SeqCst);
        self.input.take();
        if let Some(thread) = self.thread.take() {
            thread
                .join()
                .map_err(|_| WorkerError::SpawnFailed("worker thread panicked".into()))?;
        }
        Ok(())
    }
}

impl Drop for WorkerHandle {
    fn drop(&mut self) {
        self.closed.store(true, Ordering::SeqCst);
        self.input.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Create a Worker L1 or L2 handle. `code` is the JS worker script for L1
/// (initial script evaluates to a JSON string message; `onMessage` handles
/// posted messages) or the initial JSON tree snapshot for L2.
pub fn create_worker(
    factory: Arc<dyn ScriptEngineFactory>,
    code: &str,
    capability: WorkerCapability,
) -> Result<WorkerHandle, WorkerError> {
    match capability {
        WorkerCapability::L1Compute => spawn_l1(factory, code),
        WorkerCapability::L2VtreeDiff => spawn_l2(code),
    }
}

fn spawn_l1(
    factory: Arc<dyn ScriptEngineFactory>,
    code: &str,
) -> Result<WorkerHandle, WorkerError> {
    let (input_tx, input_rx) = mpsc::sync_channel::<Value>(MESSAGE_QUEUE_BOUND);
    let (output_tx, output_rx) = mpsc::sync_channel::<WorkerOutput>(MESSAGE_QUEUE_BOUND);
    let (init_tx, init_rx) = mpsc::sync_channel::<Result<(), String>>(1);
    let closed = Arc::new(AtomicBool::new(false));
    let worker_closed = Arc::clone(&closed);
    let script = code.to_string();

    let handle = thread::Builder::new()
        .name("omnilet-worker-l1".into())
        .spawn(move || {
            let (storage_tx, storage_rx) = mpsc::channel::<StorageRequest>();
            let overreach = Arc::new(AtomicBool::new(false));
            let guard_flag = Arc::clone(&overreach);
            let guard = thread::Builder::new()
                .name("omnilet-worker-l1-storage-deny".into())
                .spawn(move || deny_storage_requests(storage_rx, guard_flag));
            let guard = match guard {
                Ok(guard) => guard,
                Err(err) => {
                    let _ = init_tx.send(Err(format!("storage guard spawn failed: {err}")));
                    return;
                }
            };
            let mut engine = match factory.create(storage_tx) {
                Ok(engine) => engine,
                Err(err) => {
                    let _ = init_tx.send(Err(err.to_string()));
                    let _ = guard.join();
                    return;
                }
            };
            if init_tx.send(Ok(())).is_err() {
                return;
            }
            if let Err(err) = run_l1(&mut *engine, &script, &input_rx, &output_tx, &overreach, &worker_closed) {
                let _ = output_tx.send(WorkerOutput::Error(err));
            }
            drop(engine);
            let _ = guard.join();
        })
        .map_err(|err| WorkerError::SpawnFailed(format!("thread spawn failed: {err}")))?;

    match init_rx.recv_timeout(Duration::from_secs(10)) {
        Ok(Ok(())) => Ok(WorkerHandle {
            input: Some(input_tx),
            output: output_rx,
            thread: Some(handle),
            closed,
        }),
        Ok(Err(reason)) => {
            let _ = handle.join();
            Err(WorkerError::SpawnFailed(reason))
        }
        Err(_) => {
            let _ = handle.join();
            Err(WorkerError::SpawnFailed("engine creation timed out".into()))
        }
    }
}

const STORAGE_BARRIER_KEY: &str = "__omnilet_worker_barrier__";

fn deny_storage_requests(rx: Receiver<StorageRequest>, flag: Arc<AtomicBool>) {
    while let Ok(request) = rx.recv() {
        match request {
            StorageRequest::Get { key, reply } => {
                if key != STORAGE_BARRIER_KEY {
                    flag.store(true, Ordering::SeqCst);
                }
                let _ = reply.send(None);
            }
            StorageRequest::Set { .. } => flag.store(true, Ordering::SeqCst),
        }
    }
}

// Flush any in-flight async storageSet through the FIFO guard thread before checking
// overreach; the sentinel key itself is not treated as overreach.
fn storage_barrier(engine: &mut dyn omnilet_jsengine::ScriptEngine) -> Result<(), WorkerError> {
    engine
        .eval_to_string(&format!("storageGet('{STORAGE_BARRIER_KEY}')"))
        .map(|_| ())
        .map_err(|err| WorkerError::EvalFailed(err.to_string()))
}

fn check_overreach(overreach: &AtomicBool) -> Result<(), WorkerError> {
    if overreach.swap(false, Ordering::SeqCst) {
        Err(WorkerError::CapabilityDenied(
            "L1 worker may not access host storage or capabilities".into(),
        ))
    } else {
        Ok(())
    }
}

fn parse_worker_json(text: &str) -> Result<Option<Value>, WorkerError> {
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed == "undefined" {
        return Ok(None);
    }
    serde_json::from_str(trimmed)
        .map(Some)
        .map_err(|err| WorkerError::Protocol(format!("worker returned non-JSON: {err}")))
}

fn run_l1(
    engine: &mut dyn omnilet_jsengine::ScriptEngine,
    script: &str,
    input_rx: &Receiver<Value>,
    output_tx: &SyncSender<WorkerOutput>,
    overreach: &AtomicBool,
    closed: &AtomicBool,
) -> Result<(), WorkerError> {
    let initial = engine
        .eval_to_string(script)
        .map_err(|err| WorkerError::EvalFailed(err.to_string()))?;
    storage_barrier(engine)?;
    check_overreach(overreach)?;
    if let Some(value) = parse_worker_json(&initial)? {
        output_tx
            .send(WorkerOutput::Value(value))
            .map_err(|_| WorkerError::Shutdown)?;
    }
    while let Ok(message) = input_rx.recv() {
        if closed.load(Ordering::SeqCst) {
            break;
        }
        let message_text = serde_json::to_string(&message)
            .map_err(|err| WorkerError::Protocol(err.to_string()))?;
        let quoted = serde_json::to_string(&message_text)
            .map_err(|err| WorkerError::Protocol(err.to_string()))?;
        let dispatch = format!(
            "(function(){{var m=JSON.parse({quoted});var fn=globalThis.onMessage;if(typeof fn!=='function')return '';var r=fn(m);if(r===undefined||r===null)return '';return JSON.stringify(r);}})()"
        );
        let output = engine
            .eval_to_string(&dispatch)
            .map_err(|err| WorkerError::EvalFailed(err.to_string()))?;
        storage_barrier(engine)?;
        check_overreach(overreach)?;
        if let Some(value) = parse_worker_json(&output)? {
            output_tx
                .send(WorkerOutput::Value(value))
                .map_err(|_| WorkerError::Shutdown)?;
        }
    }
    Ok(())
}

fn spawn_l2(code: &str) -> Result<WorkerHandle, WorkerError> {
    let initial: Value = serde_json::from_str(code)
        .map_err(|err| WorkerError::SpawnFailed(format!("invalid L2 snapshot JSON: {err}")))?;
    let (input_tx, input_rx) = mpsc::sync_channel::<Value>(MESSAGE_QUEUE_BOUND);
    let (output_tx, output_rx) = mpsc::sync_channel::<WorkerOutput>(MESSAGE_QUEUE_BOUND);
    let closed = Arc::new(AtomicBool::new(false));
    let worker_closed = Arc::clone(&closed);

    let handle = thread::Builder::new()
        .name("omnilet-worker-l2".into())
        .spawn(move || {
            if let Err(err) = run_l2(initial, &input_rx, &output_tx, &worker_closed) {
                let _ = output_tx.send(WorkerOutput::Error(err));
            }
        })
        .map_err(|err| WorkerError::SpawnFailed(format!("thread spawn failed: {err}")))?;

    Ok(WorkerHandle {
        input: Some(input_tx),
        output: output_rx,
        thread: Some(handle),
        closed,
    })
}

fn run_l2(
    mut current: Value,
    input_rx: &Receiver<Value>,
    output_tx: &SyncSender<WorkerOutput>,
    closed: &AtomicBool,
) -> Result<(), WorkerError> {
    let mut seq = 0u64;
    while let Ok(next) = input_rx.recv() {
        if closed.load(Ordering::SeqCst) {
            break;
        }
        let patch = diff_vtree(&current, &next);
        seq += 1;
        let frame = DownFrame { seq, patch };
        let wire = StructuredChannel::encode_down(&frame)
            .map_err(|err| WorkerError::Protocol(err.to_string()))?;
        let value: Value = serde_json::from_str(&wire)
            .map_err(|err| WorkerError::Protocol(err.to_string()))?;
        output_tx
            .send(WorkerOutput::Value(value))
            .map_err(|_| WorkerError::Shutdown)?;
        current = next;
    }
    Ok(())
}
