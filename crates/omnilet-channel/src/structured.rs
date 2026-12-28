//! Standard-mode StructuredChannel JSON envelope (D15 + Task 4.2).

use crate::{DownFrame, EventKind, UpEvent};
use omnilet_patch::PatchError;
use serde::{Deserialize, Serialize};

#[derive(Debug, thiserror::Error)]
pub enum ChannelError {
    #[error("invalid channel JSON: {0}")]
    InvalidJson(String),
    #[error("unsupported patch schemaVersion {0}")]
    UnsupportedVersion(u32),
    #[error("invalid patch: {0}")]
    InvalidPatch(String),
    #[error("unsupported event kind: {0}")]
    InvalidKind(String),
    #[error("invalid event target")]
    InvalidTarget,
    #[error("invalid channel binary: {0}")]
    InvalidBinary(String),
}

#[derive(Serialize, Deserialize)]
struct DownWire {
    seq: u64,
    patch: omnilet_patch::Patch,
}

#[derive(Serialize, Deserialize)]
struct UpWire {
    #[serde(rename = "viewSeq")]
    view_seq: u64,
    kind: String,
    target: String,
}

/// Wire codec for the standard StructuredChannel JSON envelope.
pub struct StructuredChannel;

impl StructuredChannel {
    pub fn encode_down(frame: &DownFrame) -> Result<String, ChannelError> {
        frame.patch.validate().map_err(map_patch_error)?;
        let wire = DownWire { seq: frame.seq, patch: frame.patch.clone() };
        serde_json::to_string(&wire).map_err(|e| ChannelError::InvalidJson(e.to_string()))
    }

    pub fn decode_down(json: &str) -> Result<DownFrame, ChannelError> {
        let wire: DownWire =
            serde_json::from_str(json).map_err(|e| ChannelError::InvalidJson(e.to_string()))?;
        wire.patch.validate().map_err(map_patch_error)?;
        Ok(DownFrame { seq: wire.seq, patch: wire.patch })
    }

    pub fn encode_up(event: &UpEvent) -> Result<String, ChannelError> {
        if event.target.is_empty() {
            return Err(ChannelError::InvalidTarget);
        }
        let wire = UpWire {
            view_seq: event.view_seq,
            kind: kind_name(event.kind).to_string(),
            target: event.target.clone(),
        };
        serde_json::to_string(&wire).map_err(|e| ChannelError::InvalidJson(e.to_string()))
    }

    pub fn decode_up(json: &str) -> Result<UpEvent, ChannelError> {
        let wire: UpWire =
            serde_json::from_str(json).map_err(|e| ChannelError::InvalidJson(e.to_string()))?;
        let kind = match wire.kind.as_str() {
            "tap" => EventKind::Tap,
            "touchMove" => EventKind::TouchMove,
            "input" => EventKind::Input,
            other => return Err(ChannelError::InvalidKind(other.to_string())),
        };
        if wire.target.is_empty() {
            return Err(ChannelError::InvalidTarget);
        }
        Ok(UpEvent { view_seq: wire.view_seq, kind, target: wire.target })
    }
}

fn kind_name(kind: EventKind) -> &'static str {
    match kind {
        EventKind::Tap => "tap",
        EventKind::TouchMove => "touchMove",
        EventKind::Input => "input",
    }
}

fn map_patch_error(err: PatchError) -> ChannelError {
    match err {
        PatchError::UnsupportedVersion(v) => ChannelError::UnsupportedVersion(v),
        PatchError::BadPath(path, why) => ChannelError::InvalidPatch(format!("{path}: {why}")),
    }
}
