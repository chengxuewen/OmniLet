//! Unified logic-to-view `setData` helper (D15-1/D15-2, Task 4.4).
//! Every producer (compiled app, L2 vtree worker, test doubles) goes through
//! these helpers; envelope choice never changes patch semantics.

use crate::{DownFrame, Downstream};
use omnilet_patch::{Op, Patch, PatchError};
use serde_json::Value;

/// Push one `setData(path, value)` write into a downstream sink.
pub fn set_data<D: Downstream + ?Sized>(
    sink: &mut D,
    path: &str,
    value: Value,
) -> Result<(), PatchError> {
    let patch = Patch::new(vec![Op::Set { path: path.to_string(), value }]);
    patch.validate()?;
    sink.push(patch);
    Ok(())
}

/// Drain coalesced frames from the sink (latest-wins already applied by push).
pub fn flush_frames<D: Downstream + ?Sized>(sink: &mut D) -> Vec<DownFrame> {
    sink.flush()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::StructuredChannel;
    use crate::ring::{HEADER_BYTES, SharedRingBuffer};
    use omnilet_patch::apply_patch;
    use serde_json::json;

    #[test]
    fn invalid_path_fails_before_push() {
        let mut sink = crate::Channel::new();
        assert!(set_data(&mut sink, "bad-path", json!(1)).is_err());
        assert!(flush_frames(&mut sink).is_empty());
    }

    #[test]
    fn same_patch_survives_json_and_ring_envelopes() {
        let mut sink = crate::Channel::new();
        set_data(&mut sink, "/counter", json!(2)).unwrap();
        let frames = flush_frames(&mut sink);
        assert_eq!(frames.len(), 1);
        let json_wire = StructuredChannel::encode_down(&frames[0]).unwrap();
        let from_json = StructuredChannel::decode_down(&json_wire).unwrap();
        let mut ring = SharedRingBuffer::new(HEADER_BYTES + 256).unwrap();
        ring.push_frame(&frames[0]).unwrap();
        let from_ring = ring.pop_frame().unwrap().unwrap();
        assert_eq!(from_json, from_ring);
        let base = json!({"counter": 0});
        assert_eq!(
            apply_patch(&base, &from_json.patch).unwrap(),
            apply_patch(&base, &from_ring.patch).unwrap()
        );
    }
}
