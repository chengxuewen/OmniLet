# packages/keys — TEST-ONLY signing material

**Everything in this directory is public test material. No production key may ever live here.**

`dev-1` is an Ed25519 keypair generated for the repository's own tests and demos (D30 F3). It is
committed on purpose so a fresh clone can run the documented smoke command
(`cargo run -p omnilet-container -- --dir examples/demo-app`) and the browser tier's container leg
without a signing ceremony first.

| File | What it is |
|---|---|
| `dev-1.private.pem` | TEST-ONLY private key (PKCS#8). Signs demo/test packages. |
| `dev-1.public.pem` | the matching public key (SPKI). |
| `dev-1.public.b64` | the raw 32-byte public key, base64 — the form the container pins. |

## The rule that makes this safe

A **release** build must be given a production public key from outside the repository, or refuse to
start. That is a machine check, not a comment (D30 F3, plan slice S5). Until that check exists, this
key is labelled TEST-ONLY here, in the schema description, and in the container's pinned-key constant.

Production key custody (KMS/HSM, private keys never on console disks) is D8-2's ruling and belongs to
the console slice (E2) — it is deliberately not implemented here.

## Rotating the test key

Regenerate with `node -e "…generateKeyPairSync('ed25519')…"`, update the pinned constant in
`crates/omnilet-container`, and re-sign `examples/demo-app`. The `keyId` exists so a second
(production/standby) slot can be added later without changing the signature file's shape.
