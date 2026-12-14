# Interface delivery team (orchestration intent, host-neutral)

> A team is an orchestration intent, not a host file format. The main session is the lead.

## When

A change crosses a module boundary: a trait surface, a protocol message, a wire format, an API
contract.

## Members

- `rust-engine` — the Rust side of the boundary
- `compiler-ts` — the TypeScript side, when the contract reaches the compile side
- `code-reviewer` — checks the contract from outside the change (read-only)

## Discipline

- The contract is written down before either side implements it.
- Backward compatibility is the default; a break needs a decision entry and a migration note.
- Both sides get a consumer in the same batch (an API that nothing calls is unverified).
