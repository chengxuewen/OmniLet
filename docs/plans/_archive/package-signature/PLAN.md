# Package Signature Verification — C3 / red-line R2

> Status: ✅ delivered 2026-12-14 | opened 2026-12-14 | rulings D30 (cards 6-7 of the 2026-12-14 adjudication walk)
> All five slices landed; MVP C3 ticked on the measured tamper matrix. Deviations: the demo smoke's `probe=OK` expectation was wrong (the static demo page has no runtime, so the probe can never fire) — the end-to-end accept path is proven on a compiled package instead.
> Goal: a tampered offline package is always refused, measured — MVP C3 and release red-line R2.
> Attachments: none yet; this document is the whole plan until length earns a split (C10).

## 1. Why this slice, and why now

- C3 ("tampered samples always rejected, fail-closed, measured") is a **release red-line** (R2),
  and it is the prerequisite for the whole hot-update chain (C2) and for trusting the capability
  declarations D1 reads: an unauthenticated manifest means attacker-controlled declarations.
- Measured today: zero signature verification anywhere in `crates/`; the container entry checks
  only that `manifest.json` exists; the demo package's signature is `ZGVtbw==` — base64 of the
  word "demo", four bytes, not an ed25519 signature.

## 2. Rulings (user-adjudicated one by one, 2026-12-14)

| # | Decision | The reason that decided it |
|---|---|---|
| F1 | **Detached signature**: sign the exact bytes of `manifest.json`; the signature lives in `manifest.sig` (`algorithm`, `keyId`, `value`) | Zero canonicalization. The failure mode of package signing is two sides disagreeing about which bytes were signed; signing the shipped bytes removes the question. JCS would need a byte-identical implementation in TS and Rust |
| F2 | **`ring`** for Ed25519 verify and SHA-256 | Already in `Cargo.lock` (0.17.14, transitive), so zero new crates; it covers both primitives. Node's built-in `crypto` signs, so the TS side adds no dependency either |
| F3 | **A labelled dev-only test key is committed**; release builds must be given a production public key from outside the repo or refuse to start — enforced by a machine check, not a comment | A fresh clone must still run the documented `--dir examples/demo-app` smoke and the browser tier's container leg (PIT-12/13 paid for that twice). The security rule protects real secrets; a public test key is test material, like C3's tampered samples |

## 3. What changes

| Surface | Change |
|---|---|
| `packages/rule-schema/schema/manifest.schema.json` | `signature` leaves the manifest (it was never shipped to any external consumer); `value` gains a length constraint wherever a signature is expressed |
| `packages/rule-schema/schema/manifest-sig.schema.json` | new: `{algorithm: "ed25519", keyId: string, value: base64(64 bytes)}` |
| `packages/keys/` | dev keypair, labelled TEST-ONLY in the file itself and in a README; the public half is what the SDK pins in dev |
| `compiler/src/codegen/manifest.ts` | emit `manifest.json` without a signature field, then sign its exact bytes and write `manifest.sig` |
| `crates/omnilet-container` | verify `manifest.sig` against the pinned key(s), then verify every file's `sha256` and size; any failure = refuse to load, with an explicit error |
| release gate | a machine check that a release build does not carry the dev public key |

## 4. Slices (each leaves the tree green)

- **S1 — contract + keys**: schema amendment, the sig schema, the dev keypair, D30 recorded.
  Accept: schema tests green, no runtime behaviour changed yet.
- **S2 — signer**: the compiler emits `manifest.sig`; the demo package is re-signed.
  Accept: compiler suite green (235+), the emitted sig verifies against the dev public key.
- **S3 — verifier**: the container verifies sig + file hashes, fail-closed.
  Accept: `cargo test` green; lifecycle example still `painted=true offline_served=1 …`;
  the browser tier's container leg still green; `--dir examples/demo-app` still rc=0.
- **S4 — the red-line**: tampered-sample tests (flip a byte in a file; swap the sig; drop the sig;
  wrong key) each refused, measured. Accept: R2's mechanism standing, C3 tickable.
- **S5 — release gate + docs**: the dev-key check, SDD clause, mvp-checklist C1/C3 status, memory.

## 5. Acceptance

| Check | Command | Pass |
|---|---|---|
| Compiler suite | `pixi run pnpm --dir compiler test` | all green, count recorded |
| Rust suite | `pixi run cargo test --workspace` | all green |
| Browser tier | `cd compiler && pixi run pnpm exec playwright test` | 6/6 (its container leg loads a signed package) |
| Lifecycle | `LD_LIBRARY_PATH=$PWD/target/debug pixi run cargo run -p omnilet-cef --example cef_lifecycle` | rc=0, `painted=true offline_served=1 page_pixels=true bridge_hits=3 echo_roundtrip=true` |
| Demo smoke | `pixi run cargo run -p omnilet-container -- --dir examples/demo-app` | rc=0 |
| Tamper rejection | the S4 test set | every tampered shape refused, with a named error |
| Full sweep | `pixi run ci-all` | 16/16 |

## 6. Risks

| Risk | Guard |
|---|---|
| The browser tier and the demo smoke break the moment verification is mandatory | S2 signs before S3 verifies; both are re-run in S3's acceptance, not after |
| A committed test key leaks into a release | S5's machine check; until it exists, the key is labelled TEST-ONLY and the release path is not wired |
| Schema amendment silently breaks a consumer | the only consumers are in this repo (compiler emits, container reads, rule-schema validates); all three move in the same slice |
| `ring`'s API is written from memory | read the vendored source before use (#22 discipline) |

## 7. Open items

1. Production key custody (KMS/HSM per D8-2) is **not** in this slice — the release gate only
   refuses the dev key; where the real key comes from is the console slice's question (E2).
2. Dual-key rollover (D8-2) needs `keyId` to be honoured by the verifier; this slice pins one dev
   key and records the second slot as unimplemented rather than pretending it works.
