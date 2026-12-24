# OmniLet Decisions

> Append-only. Never rewrite historical entries. New entries take the next number (D{n}).
> This store starts at D1 with the config-neutralization surgery itself (the ported agent toolchain predates any project decision).

## Format example

## D<N>: <decision title> (YYYY-MM-DD)

- **Background**: why this came up now, what forced the question.
- **Options**: A / B / C with pros/cons (see C1 format if it was an adjudication).
- **Decision**: what was chosen, by whom (user ruling / agent recommendation accepted).
- **Rationale**: why it wins.
- **Impact**: what it locks, what it unlocks, what must be revisited when.

<!-- Real entries append below. -->

> Entries D1..D5 were moved to [decisions-archived.md](decisions-archived.md) on 2026-12-14 (threshold 60000 chars). Ids are unchanged and citations still resolve.

> Entries D6..D16 were moved to [decisions-archived.md](decisions-archived.md) on 2026-12-16 (threshold 60000 chars). Ids are unchanged and citations still resolve.

> Entries D17..D18 were moved to [decisions-archived.md](decisions-archived.md) on 2026-12-17 (threshold 60000 chars). Ids are unchanged and citations still resolve.

> Entries D19..D20 were moved to [decisions-archived.md](decisions-archived.md) on 2026-12-17 (threshold 60000 chars). Ids are unchanged and citations still resolve.

> Entries D21..D21 were moved to [decisions-archived.md](decisions-archived.md) on 2026-12-17 (threshold 60000 chars). Ids are unchanged and citations still resolve.

> Entries D22..D22 were moved to [decisions-archived.md](decisions-archived.md) on 2026-12-17 (threshold 60000 chars). Ids are unchanged and citations still resolve.

> Entries D23..D23 were moved to [decisions-archived.md](decisions-archived.md) on 2026-12-17 (threshold 60000 chars). Ids are unchanged and citations still resolve.

> Entries D24..D24 were moved to [decisions-archived.md](decisions-archived.md) on 2026-12-17 (threshold 60000 chars). Ids are unchanged and citations still resolve.

> Entries D25..D25 were moved to [decisions-archived.md](decisions-archived.md) on 2026-12-18 (threshold 60000 chars). Ids are unchanged and citations still resolve.

> Entries D26..D26 were moved to [decisions-archived.md](decisions-archived.md) on 2026-12-18 (threshold 60000 chars). Ids are unchanged and citations still resolve.

> Entries D27..D27 were moved to [decisions-archived.md](decisions-archived.md) on 2026-12-18 (threshold 60000 chars). Ids are unchanged and citations still resolve.

> Entries D28..D28 were moved to [decisions-archived.md](decisions-archived.md) on 2026-12-18 (threshold 60000 chars). Ids are unchanged and citations still resolve.

## D29: Permission granularity is the capability word; a hot update's new capability prompts on first use (2026-12-14, user ruling; audit item A19)

- **Trigger**: the 2026-12-14 doc audit found the product definition promising grants "at app, page, and
  API granularity", while the adjudicated model (D5-add5 layer 3 + D17) has one capability word and
  explicitly rejects per-API prompting. "Page granularity" exists nowhere in the ruling, and re-consent
  after a hot update had never been ruled at all (zero hits for re-consent/escalation in the tree).
- **Ruling (user)**:
  - the **capability word** is the authorization unit — declaration, grant and audit share it (D17);
  - the prompt is raised at **app granularity**: one prompt per app per capability, never per call;
  - a signed manifest may add a capability the installed version lacked; the update **applies** rather
    than being held, and the new capability **prompts on first use** — until granted, the call is
    refused (fail-closed at the capability boundary).
- **Rejected alternatives**: holding the update (ties permission changes to delivery, against D8-5's
  first law that the running version keeps running); silent carry-over (a signed package would grant
  privileges the user never consented to — WeChat/FinClip inherit silently, and this ruling
  deliberately does not follow them).
- **Landed**: `docs/dsl-spec.md` §9 (granularity + hot-update paragraphs); `docs/whitepaper.md` carries
  an errata note under the permission bullet, with the `.zh.md` original untouched (D2 — verbatim user
  text; the note annotates the rendering, it does not reword the definition).
- **No new mechanism**: the fail-closed point is the existing capability boundary
  (`omnilet.<capability>.<method>` registration, D17) — no wire change, no new event.

### D29 correction note (2026-12-14, expert panel; appended — the body above is unchanged)

- **The "No new mechanism" line is false and is withdrawn.** It claimed the fail-closed point already
  exists at the `omnilet.<capability>.<method>` boundary. That boundary validates the NAME SHAPE only
  (`crates/omnilet-cef/src/lib.rs:560-577`); dispatch looks the method up in a process-global registry
  and invokes it with no grant, no declaration and no app identity — `_browser`/`_frame` are discarded
  (`crates/omnilet-cef/src/bridge.rs:41-58`). A name-shape check cannot refuse an ungranted call.
- **What D29 therefore requires**: a grant store, a prompt channel, and a first-use interception point
  in front of dispatch. None exists today. Registered as open item **P3 (permission lane)**.
- **What survives unchanged**: the granularity ruling itself — capability word as the authorization
  unit, app-level prompting, never per-call, and "the update applies rather than being held".
- **Panel provenance**: correctness + security officers falsified the line with file:line; the evidence
  officer classified D29 as a ruling rather than a false fact. Both readings are kept: D29 IS a ruling,
  AND one sentence inside it made a falsifiable claim about code that turned out to be false.
- **Still unruled (do not infer)**: how D29's first-use prompt interacts with D5-add5's sensitivity
  tiers (low-sensitivity = grant on declaration; enterprise host = auto-grant). Walked separately.

### D29 scope note (2026-12-14, panel card 3; appended)

- **Tier model wins on whether to prompt.** D29's "prompts on first use" is narrowed to: a capability
  added by a hot update is **never silently inherited**; whether a prompt is raised is decided by
  D5-add5's layers (low-sensitivity = grant on declaration; enterprise host = auto-grant; high-sensitivity
  = prompt). Reading D29 as "always prompt" would have overturned D5-add5 without saying so.
- **Still unruled, registered not decided**: grant state on rollback/downgrade to a version declaring
  fewer capabilities; remove-then-re-add of a word; semantic expansion of an already-granted word;
  and the absence of a signed `appId` in manifest v1 (identity is the package directory name today).
  All four are inputs to open item P3, and are listed in architecture §6-b's "not yet ruled" cells.

## D30: Package signing — detached signature over the shipped bytes, ring, and a labelled dev key (2026-12-14, user-adjudicated one by one; cards 6-7)

- **Trigger**: the expert panel found zero signature verification in the tree while C3 ("tampered
  samples always rejected") is a release red-line, and the manifest's `signature.value` was the
  base64 of the word "demo". Before any code, one thing was undefined: **which bytes are signed**.
- **F1 — detached signature (user ruling C)**: sign the exact bytes of `manifest.json`; the signature
  moves to `manifest.sig` carrying `algorithm`, `keyId`, `value`. Rejected: JCS/RFC 8785 canonical
  JSON (needs a byte-identical implementation in TS and Rust — the exact place two sides drift) and
  a custom deterministic text payload (a second format to keep documented and aligned).
- **F2 — `ring`**: already in `Cargo.lock` at 0.17.14 as a transitive dependency, so a direct edge
  adds zero crates, and it supplies both Ed25519 verification and SHA-256. Node's built-in `crypto`
  signs on the compiler side (measured: 64-byte signature, verify true), so no TS dependency either.
- **F3 — dev key (user ruling A)**: a TEST-ONLY keypair is committed so a fresh clone still runs the
  documented `--dir examples/demo-app` smoke and the browser tier's container leg; a release build
  must receive a production public key from outside the repo or refuse to start, enforced by a
  machine check. Rejected: zero keys in the repo (breaks every documented load path until a signing
  script runs) and optional verification (violates fail-closed and C3).
- **Schema consequence**: `signature` leaves manifest v1 and a `manifest-sig` schema is added. The
  only consumers are in this repo (compiler emits, container reads, rule-schema validates) and all
  three move in the same slice; `schemaVersion` stays 1 because nothing was ever shipped to an
  external consumer. This amends D8-1's frozen field list and is recorded here rather than silently.
- **Not decided here**: production key custody (KMS/HSM, D8-2) belongs to the console slice (E2);
  dual-key rollover needs the verifier to honour `keyId`, and this slice pins one dev key and
  records the second slot as unimplemented.
- **Plan of record**: `docs/plans/package-signature/PLAN.md` (five slices, execution gate closed).

## D31: Skill tree aligned with the OpenDIADS donor — 10 ported, 6 retired, 22 hardened (2026-12-15, user-adjudicated one by one; 8 cards)

- **Context**: the skill tree (40 skills) had drifted from the OpenDIADS reference
  (`.refinfo/OpenDIADS/.agents/skills`, 33 skills). A read-only audit found three defects:
  (a) **dead internal pointers** — `.agents/rules/rust/{coding-style,security,patterns,testing}.md`
  cited `rust-patterns` and `rust-testing`, neither of which existed; (b) **donor-only skills with
  real value** — `skill-authoring`, `decision-lenses`, `repo-triage`, `rust-engineering`, and the
  donor's quality scaffolding (Rationalizations / Red Flags / Verification) that this repo's skills
  mostly lacked; (c) **skills with no substrate here** — 5 `openspec-*` skills for a CLI and
  `.openspec/` tree this repo does not have (D28 settled the plan shape as `PLAN.md`), plus
  `review-hardcode`, a 535-byte alias of `security-hardening`.
- **Decision** (8 cards, all adjudicated): **port 10** (`rust-patterns`, `rust-testing`,
  `rust-engineering`, `skill-authoring`, `decision-lenses`, `brainstorming`, `writing-plans`,
  `executing-plans`, `repo-triage`, `repo-audit`); **retire 6** (5 `openspec-*` + `review-hardcode`);
  **harden 22** same-name skills with Rationalizations / Red Flags / Verification. Card 5 ruled
  `repo-audit` in **with an explicit boundary** — it hands the `.agents/` tree to `ecosystem-scan`,
  the docs corpus to `doc-audit`, and code quality to `ponytail-audit`, and fills only the gap it
  owns (scripts, structure, test orphans, the gate census). Card 8 ruled all 22, not a subset.
- **Supersedes**: the 2026-12-15 earlier ruling ("do not port" the superpowers trio
  `brainstorming` / `writing-plans` / `executing-plans`). That ruling judged the *plugin* versions
  as redundant against existing skills; card 6 re-judged the *OpenDIADS-rewritten* versions, which
  are localised and mechanism-preserving, and ruled all three in. The earlier state is not deleted —
  it is superseded here, openly.
- **Alternatives rejected**: (1) keep the 6 retired skills as `inoperative` — rejected, because their
  substrate does not exist and an inoperative marker implies "waiting for a slice", not "never
  applicable"; (2) copy the donor files verbatim — rejected, every donor file names OpenDIADS
  internals (kernel/bindings/HAL specs) that would be dead pointers here; each of the 10 was
  re-scoped to this repo's real surfaces (crates, compiler/runtime/packages, pixi gates, D28 plan
  shape); (3) port the superpowers trio from the plugin cache — rejected in favour of the donor's
  localised rewrites.
- **Consequences**: skills **40 → 44** (6 retired, 10 added; 4 of the 44 are inoperative on the
  console track). `rust-patterns` / `rust-testing` dead pointers cleared — those rule files now
  resolve. The three quality sections are now present in all 22 shared-name skills. Skill-description
  token cost in the resident prompt grows; the resident memory budget is unchanged (skill bodies are
  on-demand, only descriptions size the routing surface). 10 new `TRIGGERS.md` rows added; check 9
  (both rot directions) green.
- **Evidence**: `python3 scripts/skill-lint.py` → `✓ 44 skill(s) clean`; `agent-sync` rewrote the
  `SKILL.md` and `AGENTS.md` registries; `pixi run ci-all` → `0 red / 16 check tasks`; resident
  `17 360 / 18 000`; zero remaining references to the 6 retired ids outside archives. PIT-19 records
  the removal-discipline lesson this ruling applied.

## D32: D31 follow-up — active-plan dead pointers fixed, brainstorming visual + spec self-review restored (2026-12-15, user-adjudicated one by one; 2 cards)
- **Context**: two leftovers from the superpowers plugin removal and D31 card 6. (a) Both active
  plans still pointed at removed plugin skills and at `docs/superpowers/specs/...` paths that D28
  had moved to `docs/plans/<slug>/design.md`; PIT-19's sweep stopped at `.agents/` and the
  registries and missed active plan headers. (b) D31 card 6 ported the donor `brainstorming`
  SKILL.md without the visual-check section and the spec self-review / reviewer prompt its
  upstream ships alongside.
- **Decision** (2 cards): card 1 = A — repoint `docs/plans/compile-slice1/PLAN.md` and
  `docs/plans/slice2-web-container/PLAN.md` headers to `parallel-subagent-delivery` /
  `executing-plans` and each plan's own `design.md`. Card 2 = B — restore the visual-check rule
  (re-scoped to the `local-playwright` MCP plus text/ASCII sketches, no donor web server), the
  spec self-review checklist, and a localised `spec-review-prompt.md` attachment under
  `.agents/skills/brainstorming/`. Option C (the 1,432-line donor visual-companion scripts) was
  declined: it conflicts with the skill's "No donor scripts" line and carries the upstream
  telemetry/logo fetch.
- **Consequences**: brainstorming SKILL.md gains a Visual check section and spec self-review step
  plus one small attachment; both active plan headers resolve to real skill ids and files. No
  code changes, no gate weakened.
- **Evidence**: `python3 scripts/skill-lint.py` -> 44 clean; `agent-sync` rc=0; `pixi run ci-all` ->
  16/16 green (all gates, no early exit); resident budget 17 591 / 18 000; `grep -rn 'superpowers:'
  docs/plans` returns nothing in active plans.

## D33: Docs tree English-only and reference-repo shaped (2026-12-15, user ruling)
- **Context**: `docs/` held 78 files, 36 with Chinese (2,006 lines): 8 `*.zh.md` pairs (D2 authority), 17 profiles under `reference/` (HISTORICAL), 9 plan/evidence records (RECORD), plus 万应 in the whitepaper and one Chinese word in `docs/AGENTS.md`.
- **Decision** (user 2026-12-15): option A — translate all Chinese profiles and records to English, delete the `.zh.md` pairs after their English counterparts stand alone; adopt the reference-repo tree: `contracts/` (`dsl-spec`, `devtools-spec`, `test-matrix`), `acceptance/` (`mvp-checklist`), `modules/` (index only), `governance/` (`governance-surfaces`), `reference/` English, `plans/` unchanged (D28).
- **Supersedes**: D2's pair authority for `docs/`; the docs/ entries in language-gate's FUNCTIONAL (`docs/*.zh.md`), HISTORICAL (`docs/reference/*`) and RECORD (11 paths) are retired empty. Originals remain in git history.
- **Consequences**: docs is English-only; C4 exceptions keep product data, verbatim quotations, product name outside docs, pre-C2 formatting. Plan `docs/plans/docs-english-restructure/`.
- **Landed 2026-12-15**: `c450184` D33+8 pairs removed; `3d5fe9e` contracts/acceptance/modules/governance moves+pointer sweep; `8a65da2`/`e5e54a1`/`e2f4a29` 17 profiles translated; `2fcff4c`/`ca08a56` 9 plan/evidence records translated; `789c66b` docs exemptions retired empty. Evidence: language-gate 453 scanned (0 historical, 0 record), gate-prose 188, compiler 235/235, `ci-all` 16/16, fresh clone rc=0 (23 checks), budget 17 735 / 18 000. Plan archived under `docs/plans/_archive/docs-english-restructure/`.

## D34: Agent-governance hardening — reference-repo parity across config, models, MCP, gates, memory, language, roles, skills, and cleanup (2026-12-16, user-adjudicated one by one; 10 cards + 8 re-review corrections, all A)
- **Context**: read-only analysis of `.refinfo/MediaServo`, `.refinfo/ms_rtc`, `.refinfo/OpenDIADS`, and `.refinfo/PolyOrch` against the current agent-governance layer produced 11 findings across host configuration, model assignment, MCP launchers, repo-audit coverage, truth gates, memory ledger hygiene, language gate markers, role guidance/quotas, skills, and documentation cleanup. Ten original cards were presented one at a time on 2026-12-16 and all were ruled A; a follow-up adversarial re-review produced 8 correction cards, also all ruled A. Full analysis and ruling text are recorded in `docs/plans/agent-governance-hardening/design.md` sections 4 and 6, and the implementation steps in `docs/plans/agent-governance-hardening/PLAN.md`.
- **Decision** (10 cards, all A): card 1 — harden the host config with current OpenCode v2 keys (`policies`, `permissions`, `compaction`, `watcher`, `references`, `skills`, `default_agent`, five commands) and retire deprecated keys (Task 2). Card 2 — default model `new-api/max`, five implementation roles on `new-api/max`, four review/build roles on `new-api/flash`, retire the tier document (Task 3). Card 3 — unify MCP launching on a pinned isolated-cache launcher with a shared installer and `--isolated` for Playwright (Task 4). Card 4 — rebuild `repo-audit` with corrected gap checks, a 2D nine-asset inventory, a 3D increment table, a gatekeeper log, and a mechanical report script, and retire `ecosystem-scan` (Tasks 5 and 13). Card 5 — add citation, ruling-evidence, and summary-promise gates and fix predecessor-number comments (Tasks 6 and 7). Card 6 — enforce the existing memory rotation thresholds through gates, fix pointer-boundary accounting, rotate the decisions ledger, and add a large-index gate (Task 8). Card 7 — switch the language gate to per-line CJK markers with a self-test, and add missing gate bite proofs plus an `omnilet.sh` entry-contract test (Tasks 9 and 10). Card 8 — fix dangling role guidance, add a machine-readable quota table and gate, and port governed self-evolution, execution discipline, and multi-session single-writer rules within the resident budget (Tasks 11 and 12). Card 9 — port the observability skill and harden skill-lint lifecycle checks (Task 14). Card 10 — clean up documentation drift, wire `scripts/sign-package.mjs`, update governance surfaces, and resolve the yanked `serde_derive` lock entry (Tasks 15 and 16). Re-review corrections: gate-adding tasks sync the governance surface map and member counts; rotation derives moved ids from the execution-time dry-run; the citation gate excludes plan record directories; Task 12 caps net resident additions to measured headroom; one shared MCP installer serves host launch and setup while tests compare resolved arguments; the entry-contract test isolates HOME and PATH; the CJK migration baseline is computed at execution and includes code comments and the new skill; cleanup wording reflects the real `sign-package.mjs` CLI and named tasks versus pixi passthrough commands.
- **Consequences**: new gates will enter `ci` (final target 22 members), model aliases are fixed to `new-api/max` and `new-api/flash`, MCP moves to an isolated pinned launcher, `repo-audit` is rebuilt and `ecosystem-scan` retired, the decisions ledger is rotated at execution time, and cleanup is tracked through the plan. No product-code behavior changes are in scope except the lockfile resolution.
- **Evidence**: the reference inventory and gap analysis live in `docs/plans/agent-governance-hardening/design.md`; the executable task list lives in `docs/plans/agent-governance-hardening/PLAN.md`; the entry-state checks are `pixi run gate-numbering`, `pixi run rule-ref`, `pixi run gate-memory-budget`, and `pixi run agent-sync`. The baseline recorded at planning time was `pixi run ci-all` 15/16 with `gate-cargo-deny` red from yanked `serde_derive 1.0.229`, resident budget 17,818 of 18,000 tokens, 44 skills, and 9 roles.

## D35: Code-review findings on agent-governance-hardening — four fixes adjudicated A (2026-12-16, user-adjudicated one by one; 4 cards)
- **Context**: a code review of the 18 unpushed commits `513680a..82aa620` found one blocking MCP cache recovery defect and three smaller hardening/documentation issues. All four were presented one at a time on 2026-12-16 and ruled A; implementation has not started yet.
- **Decision** (4 cards, all A): card 1 — add an explicit repair mode to the shared MCP installer for `mcp setup` and verify both installed version and `.bin` existence; host launch still fails closed on pin drift. Card 2 — make the quota gate accept both bullet-list and standalone backticked members in a `## Members` section, deduplicate names, and fail closed when the section has content but no recognized members. Card 3 — make skill-lint strip YAML inline comments outside quotes so migrated line markers do not pollute `description` values. Card 4 — correct the stale `.github/workflows/ci.yml` comment to describe the isolated `.cache/mcp/<name>` install prefix instead of root `package.json` writes.
- **Impact**: implementation touches `scripts/mcp-install.mjs`, `scripts/mcp-cli.py`, `scripts/test_mcp_gate.py`, `scripts/check-quotas.py`, `scripts/test_check_quotas.py`, `scripts/skill-lint.py`, `scripts/test_skills_surface.py`, and `.github/workflows/ci.yml`. Gate membership and the 22-member `ci` chain stay unchanged; the review findings should be fixed before pushing these commits.
- **Evidence**: review report against HEAD `82aa620`; `pixi run ci-all` reported 0 red / 22 check tasks and `git diff --check` passed. The MCP recovery defect was reproduced with a temporary fixture: shared installer raised `PIN_DRIFT` on version mismatch and returned a prefix with no `.bin` when the version matched.

### D35 addendum (2026-12-16): four fixes landed

- MCP repair mode + binary check, quota member parsing, YAML comment stripping, CI comment; evidence: `scripts/test_mcp_gate.py`, `scripts/test_check_quotas.py`, `scripts/test_skills_surface.py`, `pixi run ci-all`.
- Re-review card 1/1 (duplicate setup hint): A — error message states problem; callers print hint once; landed.

## D36: MVP roadmap plan — four adjudications and provider-based two-tier test lab (2026-12-17, user-adjudicated one by one; 4 cards + accepted optimal design)

- **Context**: after the rendering reference-library addition, the user asked for current-state analysis and a comprehensive phased plan with automated development/acceptance including UI and E2E tests. Four option cards were walked one by one; a follow-up analysis compared multi-platform simulation approaches and the user accepted the provider-based two-tier design ("optimal solution").
- **Cards (all ruled 2026-12-17)**: card 1 (HMI scope) A — full HMI self-draw stays post-MVP as Track H; 21-entry MVP checklist unchanged. Card 2 (Linux first window host + UI surface) C — <=1-day spike with pre-registered rule comparing OSR+winit vs CEF native window, implement winner. Card 3 (mobile order) A — Android first (4a), then iOS (4b); confirm macOS build/test resource before 4b. Card 4 (cross-platform/CI) C — local containerized Linux gates are immediate hard gate; platform machines/runners required per phase; no verified claim without a real run.
- **Follow-up design**: provider-based two-tier test lab — one scenario layer with native per-target providers; Tier 1 general non-Apple providers (linux-container, qemu-linux, android-emulator, qemu-windows/windows-runner); Tier 2 Apple-hardware lane (apple-local/apple-remote); no Linux-QEMU macOS path; T3-sim results never tick T4 real-device boxes.
- **Evidence**: `docs/plans/mvp-roadmap/PLAN.md` (baseline, adjudications table, Track T analysis/diagram); `docs/plans/README.md` index row; measured host facts 2026-12-17 (`/dev/kvm` present; qemu/adb/emulator absent; 12 CPUs, ~11 GiB RAM, ~373 GiB free).

## D37: Phase 2 pre-phase adjudications — seven cards, all A (2026-12-17, user-adjudicated one by one)

- **Context**: Phase 2 kickoff walk of deferred P3/P2/P1 items and G6, before any Phase 2 code; all seven cards ruled A; execution gate stays closed.
- **Rulings**: card 1 — manifest v1 requires signed `appId` (no version bump; old packages without it fail closed; re-sign fixtures/demo). Card 2 — grants are sticky per (appId, capability word), independent of version; survive update/rollback/downgrade/remove-re-add; semantic expansion needs a new word. Card 3 — MVP implements host decision callback only; no built-in prompt dialog; exclusion unchanged. Card 4 — launch supervisor records attempts + ready marker; 3 consecutive pre-ready failures roll back. Card 5 — per-app state file is truth; JSON status query; local JSONL events; named errors; dry-run mutates nothing. Card 6 — primary relocatable tar.gz install tree + dependency manifest, optional deb from same tree. Card 7 — freeze measured single-distro floor (Ubuntu 20.04 x86_64); other distros/architectures stay unmeasured; named missing-dependency error.
- **Impact**: supersedes earlier "not yet ruled" P3/P2/P1/G6 wording; full table in `docs/plans/mvp-roadmap/PLAN.md` (adjudications 6-12).
- **Evidence**: 2026-12-17 walkthrough; roadmap write-back same turn.

## D38: Phase 3 pre-phase adjudications — seven cards, all A (2026-12-17, user-adjudicated one by one)

- **Context**: Phase 3 kickoff walk of console O1 auth/ops, KMS signing-key custody, release review/canary, object-store/CDN test double, and audit model (O2), before any Phase 3 code; all seven cards ruled A; execution gate stays closed.
- **Rulings**: card 1 — local accounts + server-side sessions + fixed roles (admin/operator/reviewer), server-side permission checks, no public signup, one-time admin bootstrap, no default credentials; OIDC/SSO reserved for later. Card 2 — single-node console + PostgreSQL, `/healthz`, one-command logical backup/restore with automated round-trip test, structured logs, restore runbook; no HA/auto-failover/automatic alerting in MVP. Card 3 — local sign-only service separate from console process; private key externally supplied and never in console DB/backups/logs/frontend; console stores key metadata and signs approved manifest bytes via signer, failing closed when unavailable/unauthorized; single active keyId retained, dual-key rollover and real cloud KMS/HSM adapter deferred/unverified. Card 4 — mandatory human review, submitter != approver enforced server-side (admin not exempt), automated preflight, approved content immutable, only approved versions may be signed/published, rejection reason required, all transitions audited. Card 5 — device-level manual canary = explicit allowlist + deterministic percentage bucket by device id; missing/unmatched device gets stable only; publish canary/promote/rollback to previous approved version; pointer actions audited without re-sign/re-review; signed version-disable list as kill switch; user/region targeting, A/B metrics, auto promotion/rollback deferred. Card 6 — filesystem immutable object store + lightweight local HTTP CDN test double (no MinIO/nginx/Docker); container gains minimal HTTP update download to staging reusing existing verify/diff/atomic switch/rollback with named fail-closed errors; production CDN/HTTPS/cache unverified. Card 7 — PostgreSQL append-only audit table with fixed envelope (event id, UTC ts, actor, action, target type/id, outcome, safe detail), no secrets/tokens/private keys, admin-only read API/page, no update/delete, backed up with DB; container runtime JSONL stays local, central audit bus deferred.
- **Consequences**: Phase 3 plan Tasks 3.1-3.3 must map each card to acceptance tests; follow-ups registered: HA/auto-alerting, real cloud KMS/HSM + dual-key rollover, user/region canary and metric-driven rollout, production CDN/HTTPS/cache, container-to-console audit bus, audit retention policy.
- **Plan of record**: `docs/plans/mvp-roadmap/PLAN.md` (adjudication table 13-19 and Phase 3 Task 3.0); execution gate remains closed until explicit user go.


## D39: Phase 4 pre-phase adjudications — four cards, all A (2026-12-17, user-adjudicated one by one)

- **Context**: Phase 4 kickoff walk before any Phase 4 code, covering Worker L1/L2/L3 implementation boundary, mobile host embedding forms, C ABI surface boundary, and Android/macOS platform prerequisites; all four cards ruled A; Phase 4 execution gate stays closed until explicit user go.
- **Rulings**: card 1 — Worker three tiers in Phase 4: L1 pure-compute worker implemented on all supported platforms; L2 vtree-diff implemented as a dual-channel contract over the existing standard StructuredChannel (JSON) and HMI SharedRingBuffer binary layout, verified with in-memory/test-double view consumers; HMI L2 means contract verification only, not pixel rendering; L3 (HMI engine-internal layout/text/decode background threads) stays architecture-reserved and documented only, with no public API; full HMI renderer remains post-MVP Track H. Card 2 — mobile host embedding standard for Phase 4 is native-view embedding: Android View and iOS UIView, hosted inside a host Activity/ViewController that forwards lifecycle; container-owned Activity/VC, Fragment wrappers, and other forms are deferred thin wrappers and must not be claimed as supported yet. Card 3 — C ABI stays the single cross-language boundary as a minimal versioned v1 surface: opaque container handle, native view attach/detach, open/destroy, foreground/background, and host event callback; Android JNI and iOS Objective-C++ glue are thin translation/lifecycle layers over the C ABI; wider capability exports are deferred until real host consumers exist. Card 4 — Android prerequisite: provision the TL-1 `android-emulator` provider locally with official Android SDK command-line tools, pinned system image, headless AVD, and adb; the Android SDK license must be accepted by a human and recorded in evidence (agents never accept it); Task 4a gates on this provider being available. macOS prerequisite: no usable macOS resource is confirmed as of this ruling, so Phase 4b stays blocked/unverified and must never use a Linux-VM macOS path; `apple-local`/`apple-remote` resource confirmation remains an open prerequisite for 4b.
- **Consequences**: a future Phase 4 plan must map each card to acceptance tests and evidence: L1 worker across platforms, L2 contract tests for JSON and SharedRingBuffer envelopes, minimal C ABI v1 tests via Android/iOS demo hosts with open/foreground/background/destroy, and Android emulator E2E gated on TL-1; B1/F2 cannot be fully ticked until iOS is verified or explicitly recorded as blocked/unverified; follow-ups: macOS resource confirmation before 4b, swapping L2 HMI test-double consumer for the real Track H consumer, and expanding the C ABI only with real consumers.
- **Plan of record**: `docs/plans/mvp-roadmap/PLAN.md` (adjudication table 20-23 and Phase 4 Task 4.0); execution gate remains closed until explicit user go.


## D40: Phase 4 C ABI v1 host-to-core event dispatch — supplement to D39 card 3 (2026-12-17, user ruling A)

- **Context**: Phase 4 plan expert-panel conflict C1 found D39 card 3 enumerated the core-to-host event callback but no host-to-core exported event function, while B3 StructuredChannel requires WebView tap/input events to reach the core; the card was walked one by one and ruled A.
- **Ruling**: add `int32_t om_container_post_event(OmContainer* container, const char* event_json);` to minimal C ABI v1. It accepts a validated StructuredChannel JSON up-event (one UpEvent envelope), returns named ABI error codes on invalid argument/handle/JSON/schema/state, and is the only host-to-core event entry; all other D39 card 3 surface limits (opaque handle, view attach/detach, open/destroy, foreground/background, host event callback, thin JNI/Objective-C++ glue, no broader capability exports) remain unchanged.
- **Consequences**: Phase 4 plan `docs/plans/mvp-phase4/PLAN.md` Task 4.2 header/ABI tests and Task 4.4 channel wiring include the symbol; D39 card 3 is read together with this supplement; conflict C1 is closed.
- **Plan of record**: `docs/plans/mvp-roadmap/PLAN.md` (adjudication table row 24, rev 8) and `docs/plans/mvp-phase4/PLAN.md`.


## D41: Track T kickoff — Windows license/provider policy and macOS resource choice (2026-12-17, user-adjudicated one by one)

- **Context**: Track T kickoff left two open cards after D39: Windows base-image sourcing/licensing/provider policy (TL-2) and macOS hardware/cloud-runner choice (TL-3); both affect Phase 1b/4b prerequisites.
- **Rulings**: card T1 (A) — TL-2 accepts only user-provided licensed Windows base images or a real/cloud Windows runner (`qemu-windows`/`windows-runner`); no automatic download or shipping of Windows images; missing resources return blocked/non-zero and Phase 1b stays blocked. card T2 (A) — keep provider-neutral macOS sourcing: `apple-local` real Mac or configured `apple-remote` cloud Mac runner, no vendor/account commitment now; no macOS resource is confirmed yet, so Phase 4b, JSC and R1 stay blocked/unverified; never use Linux-VM macOS.
- **Consequences**: Track T Windows/macOS policies are fixed; TL-2/TL-3 provider adapters still wait for user-supplied resources; Phase 4 Task 4.6 remains blocked until a Mac/cloud Mac exists and Task 4.0 macOS prerequisite is not ticked.
- **Plan of record**: `docs/plans/mvp-roadmap/PLAN.md` (rev 9, adjudication table rows 25-26) and `docs/plans/mvp-phase4/PLAN.md`.


## D42: Phase 5 pre-phase adjudications — three cards, all A (2026-12-17, user-adjudicated one by one)

- **Context**: Phase 5 kickoff walk before any Phase 5 code, covering performance measurement baseline/platform gaps, R3 compiler golden whitelist process, and accept-mvp evidence source; all three cards ruled A; Phase 5 execution gate stays closed.
- **Rulings**: card P5-1 (A) — performance harness uses a fixed Linux x86_64 host as the G1 lite baseline and records environment metadata in outputs; missing-platform/standard rows stay blocked/unverified; G2 standard backfill only with measured numbers through the document/decision path; Android emulator or other T3-sim numbers are labeled non-release reference and never fill G1/G2 pass columns. Card P5-2 (A) — R3 uses a checked-in JSON golden whitelist keyed by path + sha256 with reason and approver/date; user approval is required for whitelist edits; the release gate compiles fixtures to a temp directory, compares against golden baselines, fails on any diff not matching a whitelist entry, and has bidirectional tests (unwhitelisted diff fails, whitelisted change passes). Card P5-3 (A) — `accept-mvp` reads a checked-in machine-readable evidence manifest keyed by the stable 21 checklist ids (A1..G2), validates full id coverage, status enum and evidence paths, and passes only when all 21 entries are pass with evidence; output tests use temporary fixtures for one-blocked non-zero and all-pass zero; checklist markdown wording is not parsed as a machine anchor (D24).
- **Consequences**: a future Phase 5 plan must map each card to tasks/tests and keep the execution gate closed until explicit user go; G1/G2 thresholds stay frozen; manual gates remain human-run/blocked-unverified until executed; Phase 4 plan remains the prerequisite for R1/R2/R3 full release-gate evidence.
- **Plan of record**: `docs/plans/mvp-phase5/PLAN.md` and `docs/plans/mvp-roadmap/PLAN.md` (rev 10, adjudication table rows 27-29).


## D43: Phase 4 plan detail adjudications — three cards, all A (2026-12-17, user-adjudicated one by one)

- **Context**: after D39/D40/D41 the Phase 4 plan was walked for remaining implementation details (Android SDK toolchain pinning, SharedRingBuffer v1, Worker L1 execution model); all three cards ruled A; execution gate stays closed.
- **Rulings**: card P4-D1 (A) — pin the Android toolchain in `android_versions.env` (cmdline-tools 11076708, platform android-35, build-tools 35.0.0, system image android-35 google_apis x86_64, NDK 27.2.12479018, Gradle 8.9, AGP 8.7.3); `provision_android.sh` installs into `${ANDROID_SDK_ROOT:-.tools/android-sdk}`, verifies checksums against Google's repository manifest, and accepts an existing SDK only if versions match exactly (mismatch -> doctor blocked); human license record remains mandatory; no unpinned or container-only build route in Phase 4. Card P4-D2 (A) — `SharedRingBuffer` v1 is a fixed 64 KiB instruction-zone in-memory single-producer/single-consumer ring with the 64-byte header (magic `OMRB`, version 1, capacity, head, tail, seq, reserved) and length-prefixed `seq u64 + payload` frames; named `RING_FULL`/`RING_CORRUPT`/`RING_VERSION_MISMATCH` errors; data zone reserved unused; no runtime capacity negotiation or OS shared-memory layer in Phase 4; HMI L2 remains contract verification with test-double consumers. Card P4-D3 (A) — Worker L1 runs on a dedicated host thread with a fresh engine instance/context per worker created through `ScriptEngineFactory`, communicates via `postMessage`/`onmessage` and `WorkerHandle::{post_message,recv_timeout,shutdown}`; no host storage/capability access (overreach `WORKER_CAPABILITY_DENIED`), bounded message queue/backpressure, shutdown joins and rejects new messages; L2 read-only snapshot + diff via dual channels; L3 doc-only; no per-worker OS process isolation.
- **Consequences**: Phase 4 plan Tasks 4.1/4.2/4.4/4.7 reflect these rulings; D39/D40 boundaries unchanged; no code has run; execution gate remains closed until explicit user go.
- **Plan of record**: `docs/plans/mvp-roadmap/PLAN.md` (rev 11, adjudication table rows 30-32) and `docs/plans/mvp-phase4/PLAN.md`.


## D44: Phase 4 closeout with explicit blocked/unverified iOS items (2026-12-17, user ruling A)

- **Context**: after D39 card 4 and D41 T2 recorded no confirmed macOS resource, the Phase 4 plan allowed Task 4.7 to close with blocked iOS items, but B1/B2/B4/F2/R1 still name iOS/JSC/R1; the closeout rule needed an explicit ruling.
- **Ruling**: Phase 4 may close/archive with iOS-dependent items explicitly recorded as blocked/unverified; Android 4a, C ABI, engine abstraction, dual channels, Worker contracts and Android E2E may be recorded as complete with evidence, while B1/B2/B4/F2/R1 and iOS checkboxes remain unchecked until a real Mac/cloud Mac resource is supplied and re-verification passes. `accept-mvp` must continue to return non-zero while those entries are not pass; no false completion claim is allowed.
- **Consequences**: Phase 4 plan Task 4.7 closeout must list every blocked/unverified item and reason; Phase 4 closure does not imply full-platform MVP completion; reopening 4b/JSC/R1 after a Mac resource arrives is a follow-up, not a new scope change.
- **Plan of record**: `docs/plans/mvp-roadmap/PLAN.md` (rev 12, adjudication table row 33) and `docs/plans/mvp-phase4/PLAN.md`.
## D45: Unified testlab environment/cache CLI - extend testlab instead of a new VM platform (2026-12-18, user ruling A)
- **Context**: discussion of unifying emulator/VM/OVA/KVM environment provisioning, local/cloud cache, and CLI tooling; three options were presented (A extend `scripts/testlab`, B standalone VM platform, C wrap external Vagrant/Lima/Multipass); user chose A and requested a plan with automated tests, automated acceptance, `-h` help, and a user manual.
- **Ruling**: option A - evolve `scripts/testlab` into the single CLI (`doctor`, `run`, `env list/show/config/provision`, `cache list/verify/gc`, `provider list/status/up/down`) driven by a JSON registry (`scripts/testlab/environments.json`), Python stdlib core, existing provisioning shell scripts kept as thin wrappers, `pixi` keeps the dev toolchain. Cloud cache and real `qemu-kvm`/`ova` lifecycle stay deferred with named triggers (second host or CI runner; Track T licensed Windows image); `qemu-kvm` and `ova` are declared `user-provided-only` and blocked (`PROVIDER_NOT_IMPLEMENTED`). Plan of record: `docs/plans/testlab-unified-cli/PLAN.md`.
- **Consequences**: existing `testlab doctor` and `testlab run` CLI and report contract stay backward compatible; new unit tests, acceptance suite (`testlab-accept`), `-h` help contract, and user manual expand `docs/modules/testlab.md`; no auto-download of VM images and no license auto-accept; execution gate stays closed until the user says go.

## D46: Phase 5 plan detail adjudications — B0 expert panel, eight cards all A (2026-12-18, user-adjudicated one by one)

- **Context**: after Phase 4 delivery/archival, the 5-role sequential B0 expert-panel review checked `docs/plans/mvp-phase5/PLAN.md` against roadmap rev 14, D42, D44, and D45; it produced 8 findings (R3 baseline contract, G1 measurement protocol, R1 Linux-blocked expectation, accept-mvp id sync/root, release-gate membership/semantics, stale header, R2 evidence contract, yanked dependency detail). Each finding was walked one at a time with web-searched decision lenses and ruled by the user; all 8 ruled A.
- **Rulings**: card 1 (A) R3 uses a new checked-in output baseline `compiler/tests/golden-output/counter-web-dev/` generated from the pinned `counter` web/dev compile; whitelist entries key relative path + sha256; existing `compiler/tests/golden/` stays rule-table fixtures. Card 2 (A) G1 lite uses a minimal `omnilet-perf-probe` built over the `omnilet-abi` lite feature and C ABI v1, release profile, fixed signed counter package, warmup 2 / runs 10 median cold start, wait4 peak RSS, logic first-frame, size delta against a minimal baseline stub; T3-sim remains reference-only. Card 3 (A) Linux records R1 as blocked (`JSC_REQUIRES_MACOS`, `r1: open`); release-gate and accept-mvp stay non-zero until a real macOS resource and Task 4.6 produce green three-engine evidence; skipping red-lines is forbidden. Card 4 (A) checklist leading `- [ ] <ID> ` / `- [x] <ID> ` tokens are the single machine sync source (21 unique ids) with `--root` on accept_mvp/release_gate for temporary fixtures. Card 5 (A) release_gate runs a fixed ordered suite list (test-unit, test-int, test-ui-web, test-e2e-container, test-e2e-console, mobile android/iOS, engine-consistency, check-signature, check-goldens, accept-mvp), emits `{name, command, exit_code, status, reason}`, exits 0 all pass, 1 any fail, 3 any blocked; missing suites never pass. Card 6 (A) Phase 5 header/authority refreshed to roadmap rev 14, D44/D45, and a 2026-12-18 baseline; no new doc-freshness gate. Card 7 (A) R2 uses `scripts/check_signature_fail_closed.py` (`check-signature` alias) verifying the required verify.rs cases exist and running them, writing structured `r2.json`. Card 8 (A) known-risk register requires concrete yanked dependency fields and the initial `owned_ttf_parser 0.25.1` entry tied to PIT-23 and `Cargo.lock:1790-1793`, enforced by tests.
- **Consequences**: `docs/plans/mvp-phase5/PLAN.md` updated (Tasks 5.1-5.4, baseline, adjudication record; new aliases `check-signature` by Task 5.2); Phase 5 execution gate remains NOT opened until explicit user go; Phase 4 archive and D44 blocked list are unchanged.
- **Plan of record**: `docs/plans/mvp-phase5/PLAN.md` and `docs/plans/mvp-roadmap/PLAN.md`.

## D47: G2 standard performance measurements — V8 C-ABI probe (2026-12-18, user ruling A)

- **Context**: Phase 5 closeout left G2 blocked (`PLATFORM_RESOURCE_UNAVAILABLE`) with no standard-flavor protocol or backfill ruling; the other 8 open checklist entries need unavailable macOS/iOS/Windows/CI-runner/human resources.
- **Ruling**: card A (user-adjudicated after web-searched decision lenses, 2026-12-18) — measure the standard V8 flavor with the minimal C-ABI probe, same protocol as G1 lite: compile the fixed counter web/dev fixture, sign with an ephemeral harness-only Ed25519 key, build `omnilet-perf-probe` with `--features standard` (omnilet-abi v8 only, release, stripped), emit `READY`/`FRAME`, 2 warmup + 10 runs, GNU `time -f %M` wait4 child peak RSS, size delta vs stripped minimal stub. Lock measured Linux x86_64 V8 baseline numbers in `docs/tech-whitepaper.md` §9 without inventing G2 pass/fail thresholds; record gaps explicitly (no renderer/CEF, no V8 snapshot/code-cache tuning, JSC/iOS not measured).
- **Measured baseline (fixed Linux x86_64 host, rustc 1.97.1, commit ef9bdbee, 2026-12-18)**: `coldStartMs` 6.319ms, `memoryPeakMb` 17.223MB, `firstFrameMs` 6.315ms (logic-to-host setData only), `sizeDeltaBytes` 50312032 bytes (48.0 MiB; stripped probe 50,650,184 minus minimal stub 338,152). Evidence: `docs/plans/mvp-roadmap/evidence/phase5/perf/g2-standard.json`, `task-5.1.log`.
- **Consequences**: `perf_harness.py` `--profile standard` now builds the v8 probe when the target is available and still returns blocked non-zero with `PLATFORM_RESOURCE_UNAVAILABLE` when resources are missing; `validate_output` applies G1 thresholds to lite only; G2 is measured/locked/pass with gaps recorded, while JSC/iOS remains blocked under D44. Open checklist entries reduce from 9 to 8.
- **Plan of record**: `docs/plans/mvp-phase5/PLAN.md`, `docs/plans/mvp-roadmap/PLAN.md`, `docs/modules/performance.md`.

## D48: F1 local T1 gates scoped as CI (2026-12-18, user ruling A)

- **Context**: F1 stayed open because `.github/workflows/ci.yml` never ran on a real runner; the checklist explicitly allows a ruling scoping local gates as CI, and no runner credentials exist on this host.
- **Ruling**: option A after web-searched decision lenses — `pixi run test-unit` (cargo test --workspace + clippy workspace all-targets -D warnings + pnpm -r test/golden suites) counts as CI for F1; hosted workflow verification is not claimed.
- **Evidence**: `docs/plans/mvp-roadmap/evidence/phase5/f1/local-t1-ci.log` (rc=0; 240 compiler, 22 console, 22 rule-schema, 5 runtime vitest tests plus cargo workspace tests; clippy clean).
- **Consequences**: F1 moves to pass; open checklist entries reduce to 7 (A1/A2 unverified; B1/B2/B4/F2/F3 blocked). `.github/workflows/ci.yml` runner behavior stays an accepted unverified risk until a real runner exists.
- **Plan of record**: `docs/plans/mvp-phase5/PLAN.md`, `docs/plans/mvp-roadmap/PLAN.md`, `docs/governance/known-risk-register.md`.

## D49: Linux JSC backend for R1/F2/F3 engine-semantics evidence (2026-12-18, user ruling A)

- **Context**: 7 checklist entries remained open; F2/F3 were blocked only because R1 three-engine consistency returned `JSC_REQUIRES_MACOS`. The Linux host has WebKitGTK JavaScriptCore 2.38.6 (`libjavascriptcoregtk-4.0.so.18`) installed, exposing the JSC C API.
- **Ruling**: option A after web-searched decision lenses — add a real JavaScriptCore backend for the host engine runner using the system JSC C API (new `omnilet-jsengine-jsc` crate, `omnilet-engine-runner --engine jsc` on Linux), run the shared fixtures across rquickjs/V8/JSC, and record R1/F2/F3 green only when outputs match and planted-bad red/green bite. Linux JSC is engine-semantics evidence only; iOS embedding/Objective-C glue (B1/B2/B4) remains blocked under D44. This amends D44's R1 blocked expectation for host engine semantics only.
- **Evidence**: `docs/plans/mvp-roadmap/evidence/phase5/redlines/r1.json` (`status: pass`, `r1: pass`, all three engines match both fixtures), `planted-bad.json`/`planted-bad.log` (exit 1, planted-bad diff), `f2-mapping.json` (`f2: pass`); tests `omnilet-jsengine-jsc` (2) and `omnilet-engine-runner` (4) pass, `scripts/test_engine_consistency.py` 6 tests pass.
- **Consequences**: F2 and F3 move to pass; open checklist entries reduce from 7 to 5 (A1/A2 unverified; B1/B2/B4 blocked). `.github/workflows/ci.yml` runner behavior stays unverified; Linux JSC version differs from iOS JSC and iOS platform evidence stays blocked.
- **Plan of record**: `docs/plans/mvp-phase5/PLAN.md`, `docs/plans/mvp-roadmap/PLAN.md`, `docs/contracts/test-matrix.md`, `docs/governance/known-risk-register.md`.

## D50: A2 scoped to automated browser matrix plus documented unavailable hosts (2026-12-18, user ruling A)

- **Context**: A2 stayed unverified because the runbook required a signed human record plus branded Safari and Windows/macOS desktop/install smoke. Automated evidence already ran the compiled counter web artifact 6/6 in Chromium 136, Chrome for Testing 159, Edge 159, Firefox 137 and WebKit 18.4 on Linux, with Linux signed-package window/click evidence and T4 visual record from phase1.
- **Ruling**: option A after web-searched decision lenses — A2 is satisfied for MVP by the automated browser matrix plus Linux desktop evidence, with branded macOS Safari and Windows/macOS desktop/install smoke explicitly documented as unavailable host limitations; this is a user ruling record, not a fabricated human browser-operator signature. Playwright WebKit is the supported Safari-engine proxy (derived from WebKit main branch, not branded Safari).
- **Evidence**: `docs/plans/mvp-roadmap/evidence/phase5/a2/acceptance-record.md`, `browser-matrix.log`, `browser-versions.log`, per-browser logs; phase1 `task-1.1.log` and `t4-manual.md`.
- **Consequences**: A2 moves to pass; open checklist entries reduce from 5 to 4 (A1 unverified; B1/B2/B4 blocked). Branded Safari and Windows/macOS desktop/install smoke remain unverified risks recorded in the register.
- **Plan of record**: `docs/plans/mvp-phase5/PLAN.md`, `docs/plans/mvp-roadmap/PLAN.md`, `docs/governance/known-risk-register.md`.

## D51: Positioning revision — retire external mini-program platform adaptation; B/C/D focus (2026-12-23, user ruling after strategy discussion)

- **Context**: 2026-12-23 strategy discussion asked whether mini-program compatibility is still needed in the AI era and whether the project should position on performance, industrial HMI/configuration, or cross-platform unification. AI lowers the cost of authoring mini-program code, while external multi-end compilation is commoditized and crowded (uni-app x 2026 vapor mode markets cross-platform + AI familiarity + performance); OmniLet's compiler currently has two targets `wechat|web` with default `wechat`, and A1 exists only as a WeChat DevTools human gate. Meanwhile the in-house runtime (sandbox, signed hot update, C ABI, console, Android/Linux evidence) is the differentiated asset, and the HMI self-draw renderer is not yet built (D36 Track H post-MVP; designer out of MVP per D5 addendum 4; G2 is a logic-layer V8 C-ABI probe per D47). The user confirmed the direction and asked for the docs to be revised.
- **Ruling (user, 2026-12-23)**:
  1. **Retire external mini-program platform compilation/adaptation**: WeChat output and future Alipay/Feishu/Quick App expansion leave the product scope. Keep unified DSL/TS and the own-runtime package target; own container/mobile load the `web` target package. Implementation cleanup (default target `web`, remove WeChat rules/codegen/vendor/deps/tests/goldens) is a follow-up slice; until it lands, existing WeChat code and historical evidence stay in the tree and must not be described as removed.
  2. **Keep the in-house light-app runtime** (sandbox, permissions, signing, hot update, C ABI, console, testlab) as the core; "mini-program" as an external platform target is retired, not the light-app runtime model.
  3. **B/C/D relationship**: B (high-performance runtime/self-draw HMI) is the technical foundation built now, and requires a renderer-level benchmark against WebView/CEF/Flutter/Qt before any performance claim (current G2 is logic-layer only); C (industrial/device/edge/automotive HMI configuration) is the first commercial vertical wedge, narrow slice only after 1-2 design partners, not full SCADA and not designer-in-MVP without a later ruling; D is the architecture principle (one own runtime across Linux/Android/Windows/macOS/Web and Qt/Flutter hosts via C ABI), not external mini-program targets and not a co-equal third product line.
  4. **A1 repurposed**: the WeChat DevTools sign-off criterion is retired; A1 now tracks the renderer-level performance benchmark acceptance (same fixture rendered on the own runtime; startup/memory/frame time/large-data chart or 3D vs at least one WebView/CEF baseline). A1 stays `unverified` with no pass claim; the 21-id checklist schema, `accept-mvp` and `release-gate` contracts are unchanged; 4 open entries remain (A1 unverified; B1/B2/B4 blocked by iOS) and release stays blocked until all pass.
  5. **Documentation sync**: whitepaper v1.1, architecture, contracts, checklist/manifest, manual-acceptance, known-risk register, plans, module index and status carry this scope. Archived plans and `docs/reference/` competitor profiles remain historical snapshots and are not rewritten.
- **Consequences**: external mini-program distribution/re-entry cost becomes an accepted risk (re-adding WeChat output requires rules, goldens, tests and DevTools verification); A1's old prebuilt WeChat artifact and manual runbook remain historical evidence only; the follow-up implementation slice owns compiler default-target switch and WeChat-side deletion; Phase 5 remains active and not archived while B1/B2/B4 (and the repurposed A1) are open.
- **Plan of record**: `docs/whitepaper.md` v1.1, `docs/architecture.md` v0.3, `docs/acceptance/mvp-checklist.md` v1.1, `docs/acceptance/mvp-evidence.json`, `docs/contracts/manual-acceptance.md`, `docs/governance/known-risk-register.md`, `docs/plans/mvp-roadmap/PLAN.md` rev 23, `docs/plans/mvp-phase5/PLAN.md`, `docs/plans/mvp-long-range/PLAN.md`.

## D52: iOS host, Apple JSC glue, and TL-3 apple-local adjudications — five cards, all A (2026-12-24, user-adjudicated one by one)
- **Context**: a real MacBook (x86_64 macOS, Xcode 26.5, iOS 18.x simulator runtimes) is available locally; B1/B2/B4 remain blocked by the absent iOS host/JSC/TL-3 work under D44. Five cards were walked after web-searched decision lenses; all five ruled A.
- **Rulings**: card 1 (A) macOS lane uses native host commands (`cargo`, `pnpm`, `python3`, `xcodebuild`, `xcrun simctl`) and does not add `osx-64` to `pixi.toml`; Linux gates stay `pixi run`. card 2 (A) the Rust `omnilet-jsengine-jsc` C-API backend is adapted to link Apple `JavaScriptCore.framework` and gains a `jsc` feature in `omnilet-abi`; a thin Objective-C++ host bridge plus platform glue crate counts as B2's "OC glue bridge". card 3 (A) iOS E2E uses XCUITest for real tap/home/activate/teardown interactions plus a debug-only in-app probe for WKWebView state/log markers. card 4 (A) iOS Simulator green under `apple-local` clears B1/B2/B4; T4 real-device sampling stays pending/unverified and T3-sim never ticks T4. card 5 (A) `release_gate.py` gains opt-in `--evidence` cross-host records: local `fail` is never overridden; local `blocked` becomes pass only when a tracked record matches suite name, exact command, passing status/report hash, and `run_commit` (HEAD or ancestor with changes limited to `docs/` and `.agents/`).
- **Consequences**: new round plan `docs/plans/mvp-ios-host/PLAN.md` (execution gate NOT opened); Mac lane is separate from Linux pixi gates; simulator evidence notes must be explicit in the manifest and risk register; release-gate gains fail-closed external evidence tests; MVP closeout remains blocked until the plan executes and all 21 entries pass.
- **Plan of record**: `docs/plans/mvp-ios-host/PLAN.md`, `docs/plans/README.md`, `.agents/memorys/status.md`, `docs/plans/mvp-phase5/PLAN.md`.

## D53: mvp-ios-host plan review follow-up — four cards, all A (2026-12-24, user-adjudicated one by one)
- **Context**: after D52 the 5-role expert panel review of `docs/plans/mvp-ios-host/PLAN.md` (2026-12-24) produced 12 findings; four design forks were walked with decision lenses and all ruled A; remaining findings are no-contest plan corrections folded into the plan.
- **Rulings**: card 1 (A) keep `release_gate.py --evidence <path>` and strengthen fail-closed validation: evidence file must resolve inside repo root and be git-tracked; `git status --porcelain` must have no changed/untracked paths outside `docs/` and `.agents/`; plus existing command/report-hash/run_commit rules. card 2 (A) single `scripts/build_ios_host.sh --configuration debug|release --device-udid <UDID> --package-dir <dir>` entry constructs `platform=iOS Simulator,id=<UDID>`, stages package at `<App bundle>/Resources/package`; App copies to `<Application Support>/package` with ABI data dir `<Application Support>/data`. card 3 (A) Debug+`OMNILET_E2E=1` visible toolbar with fixed accessibilityIdentifiers `omnilet-e2e-probe|storage-write|storage-read|destroy` driven by XCUITest real taps; content button taps via `app.webViews.buttons["+1"]` with coordinate fallback; release excluded via `scripts/check_ios_release_hygiene.sh`. card 4 (A) App appends structured JSONL to `<Application Support>/omnilet-e2e/events.jsonl`, truncated at E2E launch; provider reads via `simctl get_app_container` after `xcodebuild test` and renders Android-compatible markers; screenshots via `simctl io`.
- **Consequences**: plan updated with all panel fixes (default-features off for glue dependency, frozen `omnilet.h` check, explicit mobile scenario fixture/expect fields, scripts-dir unittest commands, device discovery `APPLE_SIMULATOR_MISSING`, `shasum -a 256` selection); execution gate remains NOT opened.
- **Plan of record**: `docs/plans/mvp-ios-host/PLAN.md` (adjudication record rows 6-9).

## D54: mvp-ios-host re-review residual — two cards, all A (2026-12-24, user-adjudicated one by one)
- **Context**: targeted 5-role re-review of `docs/plans/mvp-ios-host/PLAN.md` closed all 12 prior findings and left two residual cards (one HIGH: async storage Promise; one MEDIUM: missing button rect source for coordinate fallback) plus one LOW wording fix.
- **Rulings**: card 1 (A) storage-write/storage-read use `callAsyncJavaScript` with `await window.OmniLetBridge.storageSet/Get` and record resolved value or error; storage-read must resolve to `"persist"` or fail `IOS_E2E_ASSERTION_FAILED`. card 2 (A) probe state adds `buttonRect` from `getBoundingClientRect()`; XCUITest prefers `app.webViews.buttons["+1"]` and falls back to coordinate tap from `buttonRect` converted to window coordinates.
- **Consequences**: plan Task 5 updated with explicit async/rect interfaces and failing assertions; LOW wording for Task 2 test helper reuse fixed; execution gate remains NOT opened.
- **Plan of record**: `docs/plans/mvp-ios-host/PLAN.md` (adjudication record rows 10-11).

## D55: Track H opening — DisplayList v1 and deterministic headless renderer first round (2026-12-24, user ruling)

- **Context**: Phase 5 delivered/archived 2026-12-24; D51 makes HMI self-draw the B foundation/C prerequisite; long-range Phase D required a new decision/gate; T4 real-device sampling stays pending/unverified.
- **Ruling**: open Track H with Task D1 only in `docs/plans/track-h-displaylist-v1/PLAN.md` (execution gate NOT opened): new zero-backend-dependency `omnilet-displaylist` crate defines append-only binary DisplayList v1 minimal ops; new `omnilet-hmi-render` crate implements the frozen three-op `omnilet-render::Renderer` through taffy layout plus skia-safe CPU raster headless rendering with deterministic golden PNG proofs and pointer hit-test injection. Text shaping, wgpu GPU presentation, and Renderer lifecycle extension slots (resize/detach/device_lost/rect damage) stay out of D1; D2 compiler HMI target and D3 host surface/OSR remain separate rounds after D1 exit.
- **Consequences**: frozen Renderer ops unchanged; no product/performance claim; T4 remains pending.
- **Plan of record**: `docs/plans/track-h-displaylist-v1/PLAN.md`, `docs/plans/README.md`, `docs/plans/mvp-long-range/PLAN.md`, `.agents/memorys/status.md`.
