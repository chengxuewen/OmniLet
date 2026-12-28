//! Compact deterministic binary codec for HMI down-frames (D15-1).

use crate::{ChannelError, DownFrame};
use omnilet_patch::{Op, PATCH_SCHEMA_VERSION, Patch, PatchError};
use serde_json::{Map, Number, Value};

const PAYLOAD_VERSION: u8 = 1;
const MAX_DEPTH: usize = 64;
const MAX_VARINT_U64_BYTES: usize = 10;
const MAX_VARINT_U32_BYTES: usize = 5;

const OP_SET: u8 = 0;
const OP_DELETE: u8 = 1;

const VALUE_NULL: u8 = 0;
const VALUE_FALSE: u8 = 1;
const VALUE_TRUE: u8 = 2;
const VALUE_UINT: u8 = 3;
const VALUE_NEGATIVE_INT: u8 = 4;
const VALUE_FLOAT: u8 = 5;
const VALUE_STRING: u8 = 6;
const VALUE_ARRAY: u8 = 7;
const VALUE_OBJECT: u8 = 8;

/// Wire codec for the compact binary HMI down-frame envelope.
pub struct BinaryChannel;

impl BinaryChannel {
    pub fn encode_down(frame: &DownFrame) -> Result<Vec<u8>, ChannelError> {
        frame.patch.validate().map_err(map_patch_error)?;
        let mut out = Vec::new();
        out.push(PAYLOAD_VERSION);
        write_varint_u64(&mut out, frame.seq);
        write_varint_u32(&mut out, frame.patch.schema_version);
        let op_count = u32::try_from(frame.patch.ops.len())
            .map_err(|_| invalid_binary("op count exceeds u32"))?;
        write_varint_u32(&mut out, op_count);
        for op in &frame.patch.ops {
            match op {
                Op::Set { path, value } => {
                    out.push(OP_SET);
                    write_string(&mut out, path)?;
                    encode_value(&mut out, value, 0)?;
                }
                Op::Delete { path } => {
                    out.push(OP_DELETE);
                    write_string(&mut out, path)?;
                }
            }
        }
        Ok(out)
    }

    pub fn decode_down(bytes: &[u8]) -> Result<DownFrame, ChannelError> {
        let mut reader = Reader::new(bytes);
        let version = reader.take_u8()?;
        if version != PAYLOAD_VERSION {
            return Err(invalid_binary(format!(
                "unsupported payload version {version}"
            )));
        }
        let seq = reader.read_varint_u64()?;
        let schema_version = reader.read_varint_u32()?;
        if schema_version != PATCH_SCHEMA_VERSION {
            return Err(ChannelError::UnsupportedVersion(schema_version));
        }
        let op_count = reader.read_varint_u32()? as usize;
        if op_count > reader.remaining() {
            return Err(invalid_binary("op count exceeds payload size"));
        }
        let mut ops = Vec::with_capacity(op_count);
        for _ in 0..op_count {
            let tag = reader.take_u8()?;
            let path = reader.read_string()?;
            match tag {
                OP_SET => {
                    let value = decode_value(&mut reader, 0)?;
                    ops.push(Op::Set { path, value });
                }
                OP_DELETE => ops.push(Op::Delete { path }),
                other => return Err(invalid_binary(format!("unknown op tag {other}"))),
            }
        }
        if reader.remaining() != 0 {
            return Err(invalid_binary("trailing bytes after frame"));
        }
        let patch = Patch {
            schema_version,
            ops,
        };
        patch.validate().map_err(map_patch_error)?;
        Ok(DownFrame { seq, patch })
    }
}

fn encode_value(out: &mut Vec<u8>, value: &Value, depth: usize) -> Result<(), ChannelError> {
    if depth > MAX_DEPTH {
        return Err(invalid_binary("value nesting exceeds depth limit"));
    }
    match value {
        Value::Null => out.push(VALUE_NULL),
        Value::Bool(false) => out.push(VALUE_FALSE),
        Value::Bool(true) => out.push(VALUE_TRUE),
        Value::Number(number) => {
            if let Some(value) = number.as_u64() {
                out.push(VALUE_UINT);
                write_varint_u64(out, value);
            } else if let Some(value) = number.as_i64() {
                out.push(VALUE_NEGATIVE_INT);
                let zigzag = ((value as u64) << 1) ^ ((value >> 63) as u64);
                write_varint_u64(out, zigzag);
            } else if let Some(value) = number.as_f64() {
                out.push(VALUE_FLOAT);
                out.extend_from_slice(&value.to_bits().to_le_bytes());
            } else {
                return Err(invalid_binary("unsupported JSON number"));
            }
        }
        Value::String(text) => {
            out.push(VALUE_STRING);
            write_string(out, text)?;
        }
        Value::Array(items) => {
            out.push(VALUE_ARRAY);
            let len = u32::try_from(items.len())
                .map_err(|_| invalid_binary("array length exceeds u32"))?;
            write_varint_u32(out, len);
            for item in items {
                encode_value(out, item, depth + 1)?;
            }
        }
        Value::Object(map) => {
            out.push(VALUE_OBJECT);
            let len = u32::try_from(map.len())
                .map_err(|_| invalid_binary("object length exceeds u32"))?;
            write_varint_u32(out, len);
            let mut entries: Vec<(&String, &Value)> = map.iter().collect();
            entries.sort_by(|left, right| left.0.cmp(right.0));
            for (key, item) in entries {
                write_string(out, key)?;
                encode_value(out, item, depth + 1)?;
            }
        }
    }
    Ok(())
}

fn decode_value(reader: &mut Reader<'_>, depth: usize) -> Result<Value, ChannelError> {
    if depth > MAX_DEPTH {
        return Err(invalid_binary("value nesting exceeds depth limit"));
    }
    let tag = reader.take_u8()?;
    match tag {
        VALUE_NULL => Ok(Value::Null),
        VALUE_FALSE => Ok(Value::Bool(false)),
        VALUE_TRUE => Ok(Value::Bool(true)),
        VALUE_UINT => Ok(Value::Number(Number::from(reader.read_varint_u64()?))),
        VALUE_NEGATIVE_INT => {
            let zigzag = reader.read_varint_u64()?;
            let value = ((zigzag >> 1) as i64) ^ -((zigzag & 1) as i64);
            Ok(Value::Number(Number::from(value)))
        }
        VALUE_FLOAT => {
            let bits = u64::from_le_bytes(reader.take_array::<8>()?);
            let value = f64::from_bits(bits);
            Number::from_f64(value)
                .map(Value::Number)
                .ok_or_else(|| invalid_binary("non-finite float"))
        }
        VALUE_STRING => Ok(Value::String(reader.read_string()?)),
        VALUE_ARRAY => {
            let count = reader.read_varint_u32()? as usize;
            if count > reader.remaining() {
                return Err(invalid_binary("array length exceeds payload size"));
            }
            let mut items = Vec::with_capacity(count);
            for _ in 0..count {
                items.push(decode_value(reader, depth + 1)?);
            }
            Ok(Value::Array(items))
        }
        VALUE_OBJECT => {
            let count = reader.read_varint_u32()? as usize;
            if count > reader.remaining() / 2 {
                return Err(invalid_binary("object length exceeds payload size"));
            }
            let mut map = Map::with_capacity(count);
            for _ in 0..count {
                let key = reader.read_string()?;
                if map.contains_key(&key) {
                    return Err(invalid_binary(format!("duplicate object key {key:?}")));
                }
                let value = decode_value(reader, depth + 1)?;
                map.insert(key, value);
            }
            Ok(Value::Object(map))
        }
        other => Err(invalid_binary(format!("unknown value tag {other}"))),
    }
}

fn write_string(out: &mut Vec<u8>, text: &str) -> Result<(), ChannelError> {
    let len = u32::try_from(text.len()).map_err(|_| invalid_binary("string length exceeds u32"))?;
    write_varint_u32(out, len);
    out.extend_from_slice(text.as_bytes());
    Ok(())
}

fn write_varint_u64(out: &mut Vec<u8>, mut value: u64) {
    loop {
        let byte = (value & 0x7f) as u8;
        value >>= 7;
        if value == 0 {
            out.push(byte);
            return;
        }
        out.push(byte | 0x80);
    }
}

fn write_varint_u32(out: &mut Vec<u8>, value: u32) {
    write_varint_u64(out, u64::from(value));
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn remaining(&self) -> usize {
        self.bytes.len().saturating_sub(self.pos)
    }

    fn take_u8(&mut self) -> Result<u8, ChannelError> {
        let byte = self
            .bytes
            .get(self.pos)
            .copied()
            .ok_or_else(|| invalid_binary("truncated payload"))?;
        self.pos += 1;
        Ok(byte)
    }

    fn take_exact(&mut self, len: usize) -> Result<&'a [u8], ChannelError> {
        let end = self
            .pos
            .checked_add(len)
            .ok_or_else(|| invalid_binary("length overflow"))?;
        if end > self.bytes.len() {
            return Err(invalid_binary("truncated payload"));
        }
        let slice = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(slice)
    }

    fn take_array<const N: usize>(&mut self) -> Result<[u8; N], ChannelError> {
        let mut out = [0u8; N];
        out.copy_from_slice(self.take_exact(N)?);
        Ok(out)
    }

    fn read_varint_u64(&mut self) -> Result<u64, ChannelError> {
        self.read_varint(MAX_VARINT_U64_BYTES, u64::MAX)
    }

    fn read_varint_u32(&mut self) -> Result<u32, ChannelError> {
        let value = self.read_varint(MAX_VARINT_U32_BYTES, u64::from(u32::MAX))?;
        u32::try_from(value).map_err(|_| invalid_binary("varint exceeds u32"))
    }

    fn read_varint(&mut self, max_bytes: usize, max_value: u64) -> Result<u64, ChannelError> {
        let mut result = 0u64;
        let mut shift = 0u32;
        for index in 0..max_bytes {
            let byte = self.take_u8()?;
            let payload = u64::from(byte & 0x7f);
            if payload > (max_value >> shift) {
                return Err(invalid_binary("varint overflow"));
            }
            result |= payload << shift;
            if byte & 0x80 == 0 {
                if index > 0 && payload == 0 {
                    return Err(invalid_binary("overlong varint"));
                }
                return Ok(result);
            }
            shift += 7;
        }
        Err(invalid_binary("varint too long"))
    }

    fn read_string(&mut self) -> Result<String, ChannelError> {
        let len = self.read_varint_u32()? as usize;
        let bytes = self.take_exact(len)?;
        std::str::from_utf8(bytes)
            .map(str::to_owned)
            .map_err(|_| invalid_binary("string is not valid UTF-8"))
    }
}

fn invalid_binary(message: impl Into<String>) -> ChannelError {
    ChannelError::InvalidBinary(message.into())
}

fn map_patch_error(err: PatchError) -> ChannelError {
    match err {
        PatchError::UnsupportedVersion(version) => ChannelError::UnsupportedVersion(version),
        PatchError::BadPath(path, why) => ChannelError::InvalidPatch(format!("{path}: {why}")),
    }
}
