//! HMI SharedRingBuffer v1 binary envelope (D43 P4-D2, Task 4.4).
//!
//! In-memory single-producer/single-consumer ring with the fixed 64-byte `OMRB`
//! header and length-prefixed `seq u64 LE + payload` frames. The payload is the
//! compact binary `DownFrame` encoding from [`crate::BinaryChannel`], so
//! semantic equality across envelopes holds by construction. Data zone is
//! reserved unused per D5 addendum 3; there is no OS shared-memory layer or
//! runtime capacity negotiation in Phase 4.

use crate::{BinaryChannel, DownFrame};

pub const HEADER_BYTES: usize = 64;
pub const DEFAULT_INSTRUCTION_ZONE_BYTES: usize = 64 * 1024;
const MAGIC: [u8; 4] = *b"OMRB";
const VERSION: u32 = 1;
const FRAME_PREFIX_BYTES: usize = 4;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum RingError {
    #[error("RING_FULL: instruction-zone capacity exhausted")]
    Full,
    #[error("RING_CORRUPT: {0}")]
    Corrupt(String),
    #[error("RING_VERSION_MISMATCH: unsupported ring version {0}")]
    VersionMismatch(u32),
}

pub struct SharedRingBuffer {
    buf: Vec<u8>,
}

impl SharedRingBuffer {
    pub fn new(capacity_bytes: usize) -> Result<Self, RingError> {
        if capacity_bytes < HEADER_BYTES + 16 || capacity_bytes - HEADER_BYTES > u32::MAX as usize {
            return Err(RingError::Corrupt(
                "capacity must fit header plus at least one frame and u32 field".into(),
            ));
        }
        let cap = capacity_bytes - HEADER_BYTES;
        let mut buf = vec![0u8; capacity_bytes];
        buf[0..4].copy_from_slice(&MAGIC);
        write_u32(&mut buf, 4, VERSION);
        write_u32(&mut buf, 8, cap as u32);
        write_u64(&mut buf, 12, 0);
        write_u64(&mut buf, 20, 0);
        write_u64(&mut buf, 28, 0);
        Ok(Self { buf })
    }

    fn header(&self) -> Result<(usize, u64, u64), RingError> {
        if self.buf.len() < HEADER_BYTES {
            return Err(RingError::Corrupt("header truncated".into()));
        }
        if self.buf[0..4] != MAGIC {
            return Err(RingError::Corrupt("bad magic".into()));
        }
        let version = read_u32(&self.buf, 4);
        if version != VERSION {
            return Err(RingError::VersionMismatch(version));
        }
        let capacity = read_u32(&self.buf, 8) as usize;
        if capacity == 0 || capacity != self.buf.len() - HEADER_BYTES {
            return Err(RingError::Corrupt("capacity does not match buffer".into()));
        }
        let head = read_u64(&self.buf, 12);
        let tail = read_u64(&self.buf, 20);
        if tail > head || head - tail > capacity as u64 {
            return Err(RingError::Corrupt("head/tail out of range".into()));
        }
        Ok((capacity, head, tail))
    }

    fn write_bytes(&mut self, start: u64, data: &[u8], capacity: usize) {
        for (offset, byte) in data.iter().enumerate() {
            let index = HEADER_BYTES + ((start + offset as u64) as usize % capacity);
            self.buf[index] = *byte;
        }
    }

    fn read_bytes(&self, start: u64, len: usize, capacity: usize) -> Vec<u8> {
        (0..len)
            .map(|offset| {
                let index = HEADER_BYTES + ((start + offset as u64) as usize % capacity);
                self.buf[index]
            })
            .collect()
    }

    fn set_head(&mut self, head: u64) {
        write_u64(&mut self.buf, 12, head);
    }

    fn set_tail(&mut self, tail: u64) {
        write_u64(&mut self.buf, 20, tail);
    }

    fn set_seq(&mut self, seq: u64) {
        write_u64(&mut self.buf, 28, seq);
    }

    pub fn push_frame(&mut self, frame: &DownFrame) -> Result<(), RingError> {
        let (capacity, head, tail) = self.header()?;
        let payload = BinaryChannel::encode_down(frame)
            .map_err(|err| RingError::Corrupt(err.to_string()))?;
        let record_len = 8usize
            .checked_add(payload.len())
            .ok_or_else(|| RingError::Corrupt("frame length overflow".into()))?;
        let record_len_u32 = u32::try_from(record_len)
            .map_err(|_| RingError::Corrupt("frame too large".into()))?;
        let total = FRAME_PREFIX_BYTES as u64
            + record_len as u64;
        let used = head - tail;
        if total > capacity as u64 || used + total > capacity as u64 {
            return Err(RingError::Full);
        }
        let mut length_bytes = [0u8; 4];
        length_bytes.copy_from_slice(&record_len_u32.to_le_bytes());
        self.write_bytes(head, &length_bytes, capacity);
        let seq_bytes = frame.seq.to_le_bytes();
        self.write_bytes(head + 4, &seq_bytes, capacity);
        self.write_bytes(head + 12, &payload, capacity);
        self.set_head(head + total);
        self.set_seq(frame.seq);
        Ok(())
    }

    pub fn pop_frame(&mut self) -> Result<Option<DownFrame>, RingError> {
        let (capacity, head, tail) = self.header()?;
        if head == tail {
            return Ok(None);
        }
        let available = head - tail;
        if available < FRAME_PREFIX_BYTES as u64 {
            return Err(RingError::Corrupt("truncated frame prefix".into()));
        }
        let prefix = self.read_bytes(tail, FRAME_PREFIX_BYTES, capacity);
        let record_len = read_u32(&prefix, 0) as u64;
        if record_len < 8 {
            return Err(RingError::Corrupt("invalid frame length".into()));
        }
        let total = FRAME_PREFIX_BYTES as u64 + record_len;
        if total > available {
            return Err(RingError::Corrupt("truncated frame body".into()));
        }
        let seq = read_u64(&self.read_bytes(tail + 4, 8, capacity), 0);
        let payload_len = (record_len - 8) as usize;
        let payload = self.read_bytes(tail + 12, payload_len, capacity);
        let frame = BinaryChannel::decode_down(&payload)
            .map_err(|err| RingError::Corrupt(err.to_string()))?;
        if frame.seq != seq {
            return Err(RingError::Corrupt("frame sequence mismatch".into()));
        }
        self.set_tail(tail + total);
        Ok(Some(frame))
    }
}

fn write_u32(buf: &mut [u8], offset: usize, value: u32) {
    buf[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn write_u64(buf: &mut [u8], offset: usize, value: u64) {
    buf[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
}

fn read_u32(buf: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(buf[offset..offset + 4].try_into().unwrap_or([0; 4]))
}

fn read_u64(buf: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes(buf[offset..offset + 8].try_into().unwrap_or([0; 8]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Channel;
    use omnilet_patch::{Op, Patch};
    use serde_json::json;

    fn frame(seq: u64, path: &str, value: serde_json::Value) -> DownFrame {
        DownFrame {
            seq,
            patch: Patch::new(vec![Op::Set { path: path.into(), value }]),
        }
    }

    #[test]
    fn header_layout_is_omrb_v1_64_bytes() {
        let ring = SharedRingBuffer::new(DEFAULT_INSTRUCTION_ZONE_BYTES).unwrap();
        assert_eq!(&ring.buf[0..4], b"OMRB");
        assert_eq!(read_u32(&ring.buf, 4), 1);
        assert_eq!(read_u32(&ring.buf, 8), (DEFAULT_INSTRUCTION_ZONE_BYTES - HEADER_BYTES) as u32);
        assert_eq!(&ring.buf[36..64], &[0u8; 28]);
    }

    #[test]
    fn fifo_order_and_wraparound_preserved() {
        let mut ring = SharedRingBuffer::new(HEADER_BYTES + 320).unwrap();
        for seq in 1..=20u64 {
            let f = frame(seq, &format!("/k{seq}"), json!(seq));
            ring.push_frame(&f).unwrap();
            let popped = ring.pop_frame().unwrap().unwrap();
            assert_eq!(popped, f);
        }
        // Batch enough frames in flight to wrap the circular buffer.
        for seq in 21..=23u64 {
            ring.push_frame(&frame(seq, "/batch", json!(seq))).unwrap();
        }
        for seq in 21..=23u64 {
            let popped = ring.pop_frame().unwrap().unwrap();
            assert_eq!(popped.seq, seq);
            assert_eq!(popped.patch.ops[0], Op::Set { path: "/batch".into(), value: json!(seq) });
        }
        assert_eq!(ring.pop_frame().unwrap(), None);
    }

    #[test]
    fn overflow_returns_ring_full() {
        let mut ring = SharedRingBuffer::new(HEADER_BYTES + 96).unwrap();
        let mut pushed = 0;
        let mut err = None;
        for seq in 1..=20u64 {
            match ring.push_frame(&frame(seq, "/x", json!(seq))) {
                Ok(()) => pushed += 1,
                Err(e) => {
                    err = Some(e);
                    break;
                }
            }
        }
        assert!(pushed >= 1);
        assert_eq!(err, Some(RingError::Full));
    }

    #[test]
    fn corrupt_magic_and_version_are_named() {
        let mut ring = SharedRingBuffer::new(HEADER_BYTES + 128).unwrap();
        ring.buf[0] = b'X';
        assert!(matches!(ring.pop_frame(), Err(RingError::Corrupt(_))));
        let mut ring = SharedRingBuffer::new(HEADER_BYTES + 128).unwrap();
        write_u32(&mut ring.buf, 4, 7);
        assert_eq!(ring.pop_frame(), Err(RingError::VersionMismatch(7)));
    }

    #[test]
    fn corrupt_length_or_sequence_is_detected() {
        let mut ring = SharedRingBuffer::new(HEADER_BYTES + 256).unwrap();
        ring.push_frame(&frame(1, "/a", json!(1))).unwrap();
        let original = ring.buf.clone();
        let first_len = read_u32(&ring.buf, HEADER_BYTES);
        write_u32(&mut ring.buf, HEADER_BYTES, first_len + 50);
        assert!(matches!(ring.pop_frame(), Err(RingError::Corrupt(_))));
        ring.buf = original.clone();
        // Flip the stored seq byte inside the frame prefix.
        ring.buf[HEADER_BYTES + 4] ^= 0xff;
        assert!(matches!(ring.pop_frame(), Err(RingError::Corrupt(_))));
    }

    #[test]
    fn set_data_channel_frame_roundtrips_through_ring() {
        let mut channel = Channel::new();
        crate::set_data(&mut channel, "/probe", json!(1)).unwrap();
        let frames = crate::flush_frames(&mut channel);
        let mut ring = SharedRingBuffer::new(HEADER_BYTES + 256).unwrap();
        ring.push_frame(&frames[0]).unwrap();
        assert_eq!(ring.pop_frame().unwrap().unwrap(), frames[0]);
    }

    #[test]
    fn ring_payload_is_binary_codec_bytes() {
        let mut ring = SharedRingBuffer::new(HEADER_BYTES + 256).unwrap();
        ring.push_frame(&frame(1, "/x", json!(1))).unwrap();
        let payload_start = HEADER_BYTES + 12;
        assert_eq!(ring.buf[payload_start], 1);
        assert_ne!(ring.buf[payload_start], b'{');
    }

    #[test]
    fn corrupt_binary_payload_returns_corrupt() {
        let mut ring = SharedRingBuffer::new(HEADER_BYTES + 256).unwrap();
        ring.push_frame(&frame(1, "/x", json!(1))).unwrap();
        let payload_start = HEADER_BYTES + 12;
        ring.buf[payload_start] = 9;
        assert!(matches!(ring.pop_frame(), Err(RingError::Corrupt(_))));
        let mut ring = SharedRingBuffer::new(HEADER_BYTES + 256).unwrap();
        ring.push_frame(&frame(1, "/x", json!(1))).unwrap();
        let payload_start = HEADER_BYTES + 12;
        let len = read_u32(&ring.buf, HEADER_BYTES) as usize;
        ring.buf[payload_start + 10.min(len - 9) - 1] ^= 0xff;
        assert!(matches!(ring.pop_frame(), Err(RingError::Corrupt(_))));
    }
}
