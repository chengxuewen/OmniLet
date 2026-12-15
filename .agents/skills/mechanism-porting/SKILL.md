---
name: mechanism-porting
description: Execute a USER-RULED adoption of an external mechanism (agent-subagent-layer B11, N31). Takes a ruled pattern card or proposal, verifies the source, extracts the mechanism (never the content), checks constitutional Fit, and lands it through a gated batch. Use when a proposal names a mechanism to adopt/port and the user has ruled. NOT for discovery (repo-audit) or design decisions (think-before-act).
---

> **Ported** from the same-lineage upstream governance repo (`.refinfo/MediaServo`, MIT).
> Mechanism kept; product-specific content adapted to this repo. Where a command or a path
> below is generic, treat it as an example — the authority is this repo's own rules and
> `AGENTS.md` COMMANDS (`pixi run <task>`, `./omnilet.sh <task>`).

# mechanism-porting — ruled adoption, executed with gates

> This skill EXECUTES an adoption the user has already ruled. Discovery belongs to
> `repo-audit` (2B/2C pattern cards); the design decision belongs to
> `think-before-act` + the user's ruling; this skill is the porting executor
> (the "porting execution" named in repo-audit's governance boundary).

## Trigger Conditions

- A ruled proposal / pattern card names a mechanism to adopt or port.
- The user asks to "land the ruled adoption" or execute a proposal card.

## Method (input: a RULED card -- if unruled, stop and route back)

1. **Verify the source** (P-5 source priority): locally installed config >
   official docs > third-party articles. A mechanism observed only in an article
   needs a fresh source check before porting (CSR trap: render client sites first).
2. **Extract the mechanism, not the content**: state the mechanism in one sentence
   ("what problem it solves + how it works") with source evidence (repo + path).
   Porting a role list, category taxonomy, or prompt text verbatim is a violation.
3. **Fit check** against this repo's constitution: English gate (an upstream convention), append-only
   memory, gates-first, zero-copy, user start gates, quotas. A conflicting
   mechanism is rewritten-to-fit or discarded -- say which, with the reason.
4. **Minimal adaptation plan**: what lands, in which file, through which gate
   (landing + gate columns -- same hard rule as repo-audit 3D: missing either
   demotes back to backlog).
5. **Land through the ruled batch**: implement in the already-ruled batch, run the
   batch's acceptance gates, keep the diff small (mechanism ports are reviews
   like any other change).
6. **Ledger**: record provenance (source repo + path + what was borrowed vs
   rewritten) under `.refinfo/` (read-only research trees); record the outcome in
   `.agents/memorys/status.md`.

## Boundaries

- No ruling -> no port. "The community does it this way" is not a ruling.
- No discovery here: finding candidate mechanisms is `repo-audit`'s 2B/2C.
- No design authority: conflicting with the constitution is decided by the user
  (rewrite-to-fit vs discard), not by this skill.
- Content (role lists, taxonomies, prompt text) is never ported -- mechanism only.
## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "The community does it this way, that is the ruling" | A community practice is not a user ruling. No ruling, no port. |
| "The mechanism and the content are hard to separate" | Then you have not understood the mechanism. State it in one sentence or do not port it. |
| "I'll fix the constitutional conflict after it lands" | The constitution (English gate, append-only memory, gates-first) is the fit check, not a post-step. |
| "Porting the whole skill dir is faster" | Faster and wrong: content ports break the English gate and the numbering discipline. |
| "The source was cited in an article, that's enough" | An article is not the source. Re-check the upstream before porting (P-5 priority). |

## Red Flags

- A port whose source is a blog post nobody opened this session.
- Copied prose, role lists, or taxonomy from the donor rather than a re-derived mechanism.
- A constitutional conflict deferred to "after landing".
- No provenance line (source repo + path + borrowed-vs-rewritten).
- "Ruled" asserted without a D-entry or an explicit user message behind it.

## Verification (evidence)

- The ruling exists: a D-entry or an in-conversation user statement, quoted.
- The mechanism is stated in one sentence with its source path.
- The fit check is written out against each constitutional rule it touches.
- The landing diff is small and the batch's acceptance gates are quoted green.
- Provenance recorded; outcome in `status.md`.
