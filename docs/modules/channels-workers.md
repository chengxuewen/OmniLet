# Channels, unified setData, and workers (Task 4.4)

Living contract for the logic-to-view line (D15-1/D15-2, D43 P4-D2/P4-D3) and the
Phase 4 worker tiers.

## Dual envelopes, one semantic patch

- Logical format: `omnilet_patch::Patch` key-path ops over RFC 6901 JSON Pointer paths.
  Version is `schemaVersion: 1`; any newer version is refused fail-closed.
- Standard envelope: `omnilet_channel::StructuredChannel` JSON wire (`{"seq":u64,"patch":{...}}`
  down, `{"viewSeq":u64,"kind":"tap|touchMove|input","target":"..."}` up).
- HMI envelope: `omnilet_channel::SharedRingBuffer` v1 in-memory SPSC ring. Total
  instruction zone is 64 KiB by default; the first 64 bytes are the header
  (`magic[4]="OMRB"`, `version u32 LE=1`, `capacity u32 LE`, `head u64 LE`, `tail u64 LE`,
  `seq u64 LE`, reserved to 64 bytes). Frames are length-prefixed `seq u64 LE + payload`,
  where the payload is the compact binary `DownFrame` encoding from `BinaryChannel`
  (adjudications 1-B/2-A, 2026-12-28): payload version `1`, minimal LEB128 varints,
  varint seq, varint patch `schemaVersion`, varint op count, per op tag + path string
  and for `Set` a value tag (null/bool/uint/negative-int/f64/string/array/sorted-key
  object); decoder rejects unknown tags, non-canonical/overflowing varints, invalid
  UTF-8, duplicate object keys, depth >64 and trailing bytes with
  `ChannelError::InvalidBinary`. Popping decodes via `BinaryChannel`, validates patch
  schema/paths and requires decoded seq to equal the frame prefix seq. Errors are named
  `RING_FULL`, `RING_CORRUPT`, `RING_VERSION_MISMATCH`. There is no JSON fallback inside
  the ring; standard-mode JSON remains on `StructuredChannel`. The data zone is reserved
  unused per D5 addendum 3; there is no OS shared-memory layer or runtime capacity
  negotiation in Phase 4.
- Both envelopes carry identical `DownFrame` values. Applying the same frame through
  either envelope yields the same tree (verified in channel, worker, and ABI tests).

## Unified setData

- Rust: `omnilet_channel::set_data(&mut sink, path, value)` validates the pointer, pushes a
  `Set` patch into any `Downstream`, and `flush_frames(&mut sink)` drains coalesced frames
  (latest-wins per path). `set_data` rejects malformed paths before touching the sink.
- TS view helper: `runtime/src/channel.ts` builds `runtime/dist/omnilet-runtime.js`
  (classic script, global `OmniletRuntime`) exposing `setData(path, value, seq)` and
  `applyFrame(state, frame)`. `applyFrame` is immutable, rejects unknown schema versions,
  validates RFC 6901 paths/escapes and array indices, and throws on bad frames.
- `omnilet-patch` adds `diff_vtree(previous, next)` and `apply_patch(doc, patch)`; arrays are
  replaced whole, objects diff recursively with escaped pointers.

## ABI wiring

- `om_container_open` injects the `omnilet.setData` / `omnilet.createWorker` bootstrap into
  the selected compile-time engine before evaluating verified `app.js`, drains queued
  `setData` calls through the channel, and emits each frame as `OM_EVENT_FRAME` using
  `StructuredChannel` JSON.
- `omnilet.createWorker(code, capability)` requests are spawned on the host; L1 initial
  JSON results are delivered to JS `omnilet.onWorkerMessage(id, message)`.
- `om_container_post_event` decodes up-events with `StructuredChannel::decode_up` and
  dispatches them to JS `omnilet.onEvent({viewSeq, kind, target})`; any `setData` writes from
  the handler are emitted as `OM_EVENT_FRAME` events.
- Android host: `ContainerView` injects `omnilet-runtime.js` (copied from `runtime/dist` into
  APK assets by Gradle) followed by `omnilet-bridge.js`, and routes `OM_EVENT_FRAME` through
  `OmniletRuntime.applyFrame` into `window.__omniletState`.

## Workers

- `WorkerCapability` exports only `L1Compute` and `L2VtreeDiff`.
- L1 pure compute runs on a dedicated host thread; `factory.create(...)` is called inside
  that thread (engines are never moved across threads), giving each worker a fresh engine
  instance. Engine creation failure returns `WORKER_SPAWN_FAILED`. Workers get a denial-only
  storage bridge: any `storageGet`/`storageSet` marks overreach and returns
  `WORKER_CAPABILITY_DENIED`. Message queues are bounded (backpressure returns
  `WORKER_QUEUE_FULL`); `shutdown` joins the thread and rejects later `post_message` calls.
  `scripts/testlab/fixtures/engine_matrix/worker_l1.js` evaluates to `{"sum":3}` matching
  `expected_worker.json`. No per-worker OS process isolation exists in Phase 4.
- L2 holds a read-only tree snapshot and answers each posted tree with a `DownFrame`
  produced by `diff_vtree`, encoded through `StructuredChannel`; the main thread remains the
  sole writer, and the same frames pass the `SharedRingBuffer` test-double path.
- L3 (HMI engine-internal layout/text/decode background threads) is architecture-reserved:
  it has no code or exported API and does not appear in the C ABI header.
