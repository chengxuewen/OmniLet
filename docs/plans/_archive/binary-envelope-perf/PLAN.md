# Binary-Envelope Performance Optimization Implementation Plan

> Status: ✅ delivered and archived 2026-12-28 | opened 2026-12-28 | Adjudications 1-3 ruled B/A/B (2026-12-28, user-adjudicated one by one); Tasks 1-3 delivered; binary payload 3135 vs JSON 4914 bytes across 6 pinned fixtures; workspace tests and ci-all green
> Goal: replace the HMI `SharedRingBuffer` JSON payload with a true compact binary patch envelope, improve frame size deterministically, and record JSON-vs-binary encode/decode and ring timings while preserving semantic equality and named ring errors.
> Attachments: none — PLAN.md only; execution writes logs and benchmark JSON under `docs/plans/binary-envelope-perf/evidence/`.
> Rulings: user direction 2026-12-28 to continue the long-range plan with the binary-envelope performance slice; adjudications 1-3 ruled B/A/B on 2026-12-28 (user-adjudicated one by one): single binary ring envelope (no dual-format compatibility path), in-repo custom codec without new dependencies, deterministic payload-size gate plus record-only timing; D15-1/D15-2 dual envelopes, D43 P4-D2 ring contract, D51 B performance foundation, D28 plan shape, D33/C4 English-only, C2 no circled glyphs.
> Execution gate: **OPENED** 2026-12-28 by explicit user direction to continue remaining work; Tasks 1-3 run in order.

## Adjudications (2026-12-28, user-adjudicated one by one)

| # | Decision | Key note |
|---|---|---|
| 1 | B | Single binary ring envelope: redefine `SharedRingBuffer` v1 payload as compact binary and remove the JSON-in-ring path; no v1/v2 dual-format compatibility branch (early-development ruling) |
| 2 | A | In-repo custom deterministic binary codec in `omnilet-channel` for `DownFrame`/`Patch`/JSON values; no new dependency, schema file, or codegen toolchain |
| 3 | B | Deterministic gate: binary payload bytes strictly smaller than JSON on the pinned fixture set; encode/decode/ring timings are recorded as evidence, not gated |

## Global Constraints

- `omnilet-channel` adds no new dependency; `Cargo.lock` stays unchanged.
- JSON `StructuredChannel` and up-events are unchanged; binary codec applies to `DownFrame`/`Patch` used by the HMI ring.
- Both envelopes carry identical `DownFrame` values and applying the same frame yields the same tree.
- Ring header remains 64 bytes: magic `OMRB`, `version u32 LE = 1`, capacity, head, tail, seq, reserved; frame prefix remains `len u32 LE + seq u64 LE + payload`. Named errors remain `RING_FULL`, `RING_CORRUPT`, `RING_VERSION_MISMATCH`.
- Per adjudication 1-B there is no JSON payload fallback in `SharedRingBuffer`: payload bytes are the binary codec output only.
- Binary codec limits: depth <=64, canonical minimal LEB128 varints, strict UTF-8, duplicate object keys rejected, trailing bytes rejected, schema version mismatch fail-closed (`UnsupportedVersion`), malformed bytes named `ChannelError::InvalidBinary`.
- Pinned fixture set: `single_set`, `multi_op_mixed`, `unicode_text`, `large_array`, `large_object`, `empty_patch`; deterministic test requires binary bytes < JSON bytes for every fixture and total.
- Timing numbers are record-only evidence from one fixed Linux host; no latency threshold gate is added.
- No DisplayList op/version change, no C ABI header/export change, no worker protocol change, no OS shared-memory layer or runtime capacity negotiation.
- English-only tracked docs/comments (D33/C4), no circled glyphs (C2), files <=800 lines, tests fail first (RED then GREEN).

## Review Focus

1. **Malformed binary input panics or misdecodes**: truncated, overlong varint, unknown tag, invalid UTF-8, duplicate object key, excessive depth, trailing byte, wrong payload version, and wrong patch schema version must return named errors, never panic or silently accept (Task 1 malformed-input tests).
2. **JSON number precision/type drift**: `u64` max, `i64` min, negative/positive integers, floats, booleans, null, arrays, objects and Unicode strings roundtrip exactly through binary and compare equal to the JSON envelope (Task 1 value-kind and semantic-equality tests).
3. **Ring corruption detection weakened after removing JSON sequence duplicate**: frame-prefix seq flip still fails because binary payload carries seq and `pop_frame` verifies equality; length/truncation/version/tag corruption returns `RingError::Corrupt` (Task 2 ring tests; existing corrupt tests updated only where payload bytes changed).
4. **Deterministic size gate passes trivially or fixture set is too weak**: six pinned fixtures cover small/large strings, Unicode, mixed ops, arrays, objects and empty patch; test asserts per-fixture and total binary < JSON (Task 1 size test).
5. **Timing numbers overclaimed as a performance gate**: benchmark JSON records bytes and nanoseconds per operation on the fixed host; only byte size is asserted in tests; evidence log labels timings record-only (Task 3 benchmark/evidence).

---

### Task 1: Deterministic binary codec for DownFrame/Patch

**Files:**
- Create: `crates/omnilet-channel/src/binary.rs`
- Modify: `crates/omnilet-channel/src/lib.rs` (declare `pub mod binary; pub use binary::BinaryChannel;`)
- Modify: `crates/omnilet-channel/src/structured.rs` (add `ChannelError::InvalidBinary(String)`)
- Test: `crates/omnilet-channel/tests/binary_envelope.rs`

**Interfaces:**
- Produces:
  - `pub struct BinaryChannel;`
  - `BinaryChannel::encode_down(frame: &DownFrame) -> Result<Vec<u8>, ChannelError>`
  - `BinaryChannel::decode_down(bytes: &[u8]) -> Result<DownFrame, ChannelError>`
  - `ChannelError::InvalidBinary(String)` for malformed/truncated/unknown-tag/depth/duplicate/trailing/length errors; patch validation keeps `UnsupportedVersion` / `InvalidPatch`.
- Wire layout (payload bytes):
  - `u8 payload_version = 1` (any other value -> `InvalidBinary`)
  - `varint u64 seq`
  - `varint u32 schema_version` (must equal `PATCH_SCHEMA_VERSION`; otherwise `UnsupportedVersion`)
  - `varint u32 op_count`
  - per op: `u8 op_tag` (`0 = Set`, `1 = Delete`), then path `varint u32 len + UTF-8 bytes`; for `Set`, then value:
    - `0` null, `1` false, `2` true, `3` positive/zero integer as `varint u64`, `4` negative integer as zigzag `varint i64`, `5` f64 bits little-endian (8 bytes), `6` string (`varint len + UTF-8`), `7` array (`varint count + values`), `8` object (`varint count + sorted key strings + values`)
  - LEB128 varints are minimal/canonical; decoder rejects overlong, truncated, and overflowing encodings; object keys encoded in sorted order and duplicate decoded keys rejected; nesting depth >64 rejected.
- `encode_down` calls `frame.patch.validate()` before writing; `decode_down` validates decoded patch and rejects trailing bytes.

- [x] **Step 1: Write the failing tests**

```rust
use omnilet_channel::{
    BinaryChannel, ChannelError, DownFrame, EventKind, StructuredChannel, UpEvent,
};
use omnilet_patch::{Op, Patch, apply_patch};
use serde_json::{Value, json};

fn fixtures() -> Vec<(&'static str, DownFrame)> {
    let array_items: Vec<Value> = (0..100)
        .map(|i| json!({"id": i, "name": format!("item-{i}"), "active": i % 2 == 0}))
        .collect();
    let object = json!({
        "title": "config",
        "flags": {"a": true, "b": false},
        "limits": [1, 2, 3],
        "nested": {"deep": {"value": "x"}},
    });
    vec![
        ("single_set", DownFrame { seq: 1, patch: Patch::new(vec![Op::Set { path: "/counter".into(), value: json!(1) }]) }),
        ("multi_op_mixed", DownFrame { seq: 42, patch: Patch::new(vec![
            Op::Set { path: "/label".into(), value: json!("hello") },
            Op::Set { path: "/flag".into(), value: json!(true) },
            Op::Set { path: "/none".into(), value: Value::Null },
            Op::Set { path: "/ratio".into(), value: json!(1.5) },
            Op::Set { path: "/items".into(), value: json!([1, "two", {"three": 3}]) },
            Op::Delete { path: "/obsolete".into() },
        ]) }),
        ("unicode_text", DownFrame { seq: 7, patch: Patch::new(vec![Op::Set { path: "/title".into(), value: json!("\u{4e07}\u{5e94}\u{753b}\u{5eca} ASCII 12345") }]) }),
        ("large_array", DownFrame { seq: 9, patch: Patch::new(vec![Op::Set { path: "/items".into(), value: Value::Array(array_items) }]) }),
        ("large_object", DownFrame { seq: 12, patch: Patch::new(vec![Op::Set { path: "/config".into(), value: object }]) }),
        ("empty_patch", DownFrame { seq: 3, patch: Patch::new(vec![]) }),
    ]
}

#[test]
fn json_and_binary_frames_are_semantically_equal() {
    let base = json!({"counter": 0, "obsolete": "old"});
    for (name, frame) in fixtures() {
        let json_wire = StructuredChannel::encode_down(&frame).unwrap();
        let from_json = StructuredChannel::decode_down(&json_wire).unwrap();
        let binary_wire = BinaryChannel::encode_down(&frame).unwrap();
        let from_binary = BinaryChannel::decode_down(&binary_wire).unwrap();
        assert_eq!(from_json, from_binary, "{name}");
        assert_eq!(
            apply_patch(&base, &from_json.patch).unwrap(),
            apply_patch(&base, &from_binary.patch).unwrap(),
            "{name}"
        );
    }
}

#[test]
fn binary_payload_is_strictly_smaller_than_json_fixture_set() {
    let mut json_total = 0;
    let mut binary_total = 0;
    for (name, frame) in fixtures() {
        let json_len = StructuredChannel::encode_down(&frame).unwrap().len();
        let binary_len = BinaryChannel::encode_down(&frame).unwrap().len();
        assert!(binary_len < json_len, "{name}: binary={binary_len} json={json_len}");
        json_total += json_len;
        binary_total += binary_len;
    }
    assert!(binary_total < json_total, "binary={binary_total} json={json_total}");
}

#[test]
fn binary_codec_preserves_value_kinds_and_number_edges() {
    let value = json!({
        "null": null,
        "false": false,
        "true": true,
        "u64": u64::MAX,
        "i64": i64::MIN,
        "zero": 0,
        "negative": -7,
        "float": 1.5,
        "negative_float": -2.25,
        "string": "nul\u{0000}and \u{4e07}\u{5e94}",
        "array": [1, 2.5, null, {"k": "v"}],
    });
    let frame = DownFrame { seq: u64::MAX, patch: Patch::new(vec![Op::Set { path: "/values".into(), value }]) };
    let bytes = BinaryChannel::encode_down(&frame).unwrap();
    assert_eq!(BinaryChannel::decode_down(&bytes).unwrap(), frame);
}

#[test]
fn binary_codec_rejects_malformed_inputs_with_named_errors() {
    let frame = DownFrame { seq: 1, patch: Patch::new(vec![Op::Set { path: "/x".into(), value: json!(1) }]) };
    let valid = BinaryChannel::encode_down(&frame).unwrap();
    assert!(matches!(BinaryChannel::decode_down(&[]), Err(ChannelError::InvalidBinary(_))));
    let mut wrong_version = valid.clone();
    wrong_version[0] = 9;
    assert!(matches!(BinaryChannel::decode_down(&wrong_version), Err(ChannelError::InvalidBinary(_))));
    let mut truncated = valid.clone();
    truncated.pop();
    assert!(matches!(BinaryChannel::decode_down(&truncated), Err(ChannelError::InvalidBinary(_))));
    let mut trailing = valid.clone();
    trailing.push(0);
    assert!(matches!(BinaryChannel::decode_down(&trailing), Err(ChannelError::InvalidBinary(_))));
    let mut bad_op = valid.clone();
    bad_op[3] = 9;
    assert!(matches!(BinaryChannel::decode_down(&bad_op), Err(ChannelError::InvalidBinary(_))));
    let bad_schema = DownFrame {
        seq: 1,
        patch: Patch { schema_version: 2, ops: vec![] },
    };
    assert!(matches!(
        BinaryChannel::encode_down(&bad_schema),
        Err(ChannelError::UnsupportedVersion(2))
    ));
}
```

Add assertions (in the same test or a helper) for overlong varint, invalid UTF-8 string, duplicate object key, nesting depth 65, and invalid patch path; keep tests deterministic with no timing assertions.

- [x] **Step 2: Run them and watch them fail**

Run: `pixi run cargo test -p omnilet-channel --test binary_envelope`
Expected: FAIL — `BinaryChannel`/`InvalidBinary` not found (compile failure).

- [x] **Step 3: Implement `binary.rs`, export it, and add `InvalidBinary`**

Implement canonical LEB128 read/write with explicit byte caps (`u32` max 5, `u64` max 10), a depth parameter threaded through value encode/decode, sorted object keys on encode, duplicate-key check on decode, strict `std::str::from_utf8`, and trailing-byte check after decode. Map encode errors from `frame.patch.validate()` exactly like `StructuredChannel`: `UnsupportedVersion(v)` and `InvalidPatch(format!("{path}: {why}"))`.

- [x] **Step 4: Run tests and focused gates**

Run: `pixi run cargo test -p omnilet-channel --test binary_envelope`
Expected: PASS, 4 tests.
Run: `pixi run cargo test -p omnilet-channel && pixi run cargo clippy -p omnilet-channel --all-targets -- -D warnings`
Expected: PASS.

- [x] **Step 5: Commit**

```bash
git add crates/omnilet-channel/src/binary.rs crates/omnilet-channel/src/lib.rs crates/omnilet-channel/src/structured.rs crates/omnilet-channel/tests/binary_envelope.rs
git commit -m "feat(channel): add deterministic binary down-frame codec"
```

---

### Task 2: Replace SharedRingBuffer payload with the binary codec

**Files:**
- Modify: `crates/omnilet-channel/src/ring.rs` (remove `StructuredChannel` payload path; encode/decode `BinaryChannel`; update module docs/tests)
- Test: `crates/omnilet-channel/tests/binary_envelope.rs` (add ring semantic/corruption tests) and `crates/omnilet-channel/src/ring.rs` unit tests

**Interfaces:**
- Consumes: `BinaryChannel::{encode_down, decode_down}` from Task 1.
- Produces: `SharedRingBuffer::{push_frame, pop_frame}` whose payload bytes are the Task 1 binary encoding of `DownFrame`; frame prefix remains `len u32 LE + seq u64 LE`; payload carries `seq` and `pop_frame` verifies decoded `frame.seq == prefix seq`; `BinaryChannel` errors map to `RingError::Corrupt(err.to_string())` except ring `Full`/`VersionMismatch` remain unchanged.

- [x] **Step 1: Update/add failing ring tests**

Add to `crates/omnilet-channel/tests/binary_envelope.rs`:

```rust
#[test]
fn ring_roundtrips_binary_frames_and_matches_json_semantics() {
    let mut ring = omnilet_channel::SharedRingBuffer::new(64 * 1024).unwrap();
    for (_, frame) in fixtures() {
        ring.push_frame(&frame).unwrap();
    }
    for (name, expected) in fixtures() {
        let popped = ring.pop_frame().unwrap().unwrap();
        assert_eq!(popped, expected, "{name}");
        let json_frame = StructuredChannel::decode_down(
            &StructuredChannel::encode_down(&expected).unwrap(),
        ).unwrap();
        assert_eq!(popped, json_frame, "{name}");
    }
    assert_eq!(ring.pop_frame().unwrap(), None);
}

#[test]
fn ring_corrupt_binary_payload_returns_named_error() {
    let mut ring = omnilet_channel::SharedRingBuffer::new(64 * 1024).unwrap();
    ring.push_frame(&fixtures()[0].1).unwrap();
    // corrupt first payload byte (payload starts after 64-byte header + 4 len + 8 seq)
    ring.corrupt_payload_for_test();
    assert!(matches!(ring.pop_frame(), Err(omnilet_channel::RingError::Corrupt(_))));
}
```

The plan implementer should expose the corruption mutation through a `#[cfg(test)]` helper in `ring.rs` (ring module unit test) rather than a public test-only API; keep the integration test focused on public push/pop/version/overflow behavior and put byte mutation in `ring.rs` unit tests.

- [x] **Step 2: Run them and watch them fail**

Run: `pixi run cargo test -p omnilet-channel --test binary_envelope`
Expected: FAIL — ring still serializes JSON / payload corruption test fails.

- [x] **Step 3: Implement binary payload in `ring.rs`**

Replace `StructuredChannel::encode_down/decode_down` with `BinaryChannel::encode_down/decode_down`; remove UTF-8/JSON decode path; keep the 64-byte header, length/seq framing, wraparound, `Full`, `Corrupt`, `VersionMismatch` behavior; update module docs to say payload is the compact binary `DownFrame` layout. Keep `Seq` duplicate check: decoded `frame.seq` must equal prefix `seq`. Add ring unit tests: corrupt payload version/tag/length returns `Corrupt`, flipped prefix seq returns `Corrupt`, and payload bytes are not JSON (`payload` starts with version byte `1`, not `{`).

- [x] **Step 4: Run channel + dependent crate tests**

Run: `pixi run cargo test -p omnilet-channel && pixi run cargo test -p omnilet-worker --test worker_contract && pixi run cargo test -p omnilet-abi --test channels_workers`
Expected: PASS (existing ring consumers remain green; no test edits in worker/ABI).

- [x] **Step 5: Commit**

```bash
git add crates/omnilet-channel/src/ring.rs crates/omnilet-channel/tests/binary_envelope.rs
git commit -m "perf(channel): store binary down-frames in the HMI ring"
```

---

### Task 3: Benchmark evidence, contract docs, and closeout

**Files:**
- Create: `crates/omnilet-channel/examples/envelope_bench.rs`
- Modify: `pixi.toml` (add `measure-envelope = "cargo run --release -q -p omnilet-channel --example envelope_bench --"`)
- Modify: `docs/modules/channels-workers.md` (binary ring payload contract; remove JSON-in-ring statement)
- Modify: `docs/modules/performance.md` (add envelope benchmark command/evidence pointer)
- Create: `docs/plans/binary-envelope-perf/evidence/envelope-bench.json`, `binary-envelope.log`
- Modify: `docs/plans/README.md`, `.agents/memorys/status.md`
- Optionally update stale comments in `crates/omnilet-channel/Cargo.toml`, `crates/omnilet-patch/src/lib.rs` and `crates/omnilet-channel/src/ring.rs` docs.

**Interfaces:**
- Consumes: Task 1 `BinaryChannel`, Task 2 `SharedRingBuffer`.
- Produces: `envelope_bench` CLI accepting `--iterations <usize>` (default 10000), `--warmup <usize>` (default 1000), and optional `--out <path>`; prints/writes JSON:
  ```json
  {
    "schemaVersion": 1,
    "iterations": 10000,
    "warmup": 1000,
    "fixtures": [
      {"name": "single_set", "jsonBytes": 0, "binaryBytes": 0,
       "jsonEncodeNs": 0.0, "jsonDecodeNs": 0.0,
       "binaryEncodeNs": 0.0, "binaryDecodeNs": 0.0,
       "ringPushPopNs": 0.0}
    ]
  }
  ```
  Exit non-zero if any fixture has `binaryBytes >= jsonBytes`; timing fields are record-only.

- [x] **Step 1: Write benchmark example**

Use the six pinned fixture names/contents from Task 1; measure with `std::time::Instant` after warmup over a fixed loop; use one `SharedRingBuffer::new(64 * 1024)` for ring push/pop pairs (push then pop each iteration). Do not add a timing assertion or external dependency; write JSON via `serde_json`.

- [x] **Step 2: Verify benchmark and record evidence**

Run:
`pixi run measure-envelope -- --iterations 20000 --warmup 1000 --out docs/plans/binary-envelope-perf/evidence/envelope-bench.json`
Expected: exit 0; JSON contains six fixtures with `binaryBytes < jsonBytes`; record the command, fixture byte table, and timing table in `binary-envelope.log` with a note that timings are fixed-host record-only.

- [x] **Step 3: Update contract/docs**

In `docs/modules/channels-workers.md` replace the HMI payload sentence with the Task 1 wire layout summary and note the early-dev single-envelope ruling (no JSON fallback in ring); keep dual-envelope semantic equality and named error contract text. Update `docs/modules/performance.md` with `measure-envelope` command/evidence pointer. Update `docs/plans/README.md` row to delivered and `.agents/memorys/status.md` Next steps with the measured binary size/timing summary.

- [x] **Step 4: Full gates and closeout**

Run:
- `pixi run cargo test -p omnilet-channel --test binary_envelope` — expected PASS, all tests.
- `pixi run cargo test --workspace` — expected previous 374 passed + 15 ignored plus the new tests; record exact count.
- `pixi run test-unit` — expected compiler 272, console 22, runtime 5, rule-schema 22, clippy clean.
- `pixi run gate-gallery-parity` — expected unchanged green (`states=10`, `state_pixel_min=98.98%`).
- `pixi run language-gate`, `pixi run gate-prose`, `pixi run gate-numbering`, `pixi run gate-memory-budget` — expected PASS (status trimmed if needed to stay <=18000 tokens).
- `pixi run ci-all` — expected `ci-all: 0 red / 24 check tasks`.

Move the plan to `docs/plans/_archive/binary-envelope-perf/` by `git mv` after staging, update README link, tick checkboxes, commit and push.

```bash
git add crates/omnilet-channel/examples/envelope_bench.rs pixi.toml docs/modules/channels-workers.md docs/modules/performance.md docs/plans/binary-envelope-perf docs/plans/_archive/binary-envelope-perf docs/plans/README.md .agents/memorys/status.md
git commit -m "docs(channel): record binary envelope performance evidence"
git push origin master
```

---

## Self-review checklist

- [x] Every ruling maps to work: 1-B single binary ring payload (Task 2 removes JSON path), 2-A custom codec (Task 1), 3-B deterministic size test + record-only timings (Task 1/3).
- [x] Every behavior task has a RED test before code: Task 1 compile-fails before `binary.rs`; Task 2 ring tests fail before ring swap; Task 3 benchmark/evidence is verification/docs closeout.
- [x] Every Produces name is consumed: `BinaryChannel`, `InvalidBinary`, `SharedRingBuffer` binary payload feed Task 2/3.
- [x] All commands are real pixi/cargo forms; no new dependencies.
- [x] Review Focus lines each pin a test/guard: malformed inputs/value kinds/ring corruption/size gate/record-only timing.
