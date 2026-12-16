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

## D17: Capability naming = permission unit (2026-10-19, user ruling A)

- Ruling: register_bridge names MUST be `omnilet.<capability>.<method>`; the capability segment IS the permission unit — declaration (manifest), grant (3-layer model), audit log, and API prefix share ONE word, zero mapping tables. Non-conforming names rejected at registration.
- Evidence: five ecosystems converge independently on name-as-permission (Chrome extensions `chrome.<api>` + manifest permissions one-word — most isomorphic: third-party code in host + review + store; Android `android.permission.X`; Web `navigator.geolocation` object=permission; QuickApp `<feature name>` already adopted D5 add5; HarmonyOS `ohos.permission.X`). WeChat's 2-segment `wx.xxx` is the DISCONFIRMING case (name/permission split → dual-table drift is its known audit-rejection pain). Electron free-channels rejected as scenario-incomparable (first-party apps, no third-party governance need).
- Word shape `omnilet.storage.set()` mirrors `chrome.storage.set()` — zero migration friction for extension-ecosystem developers.
- Deferred by design (open, own card someday): business-facing wx.* compatibility SURFACE (migration sweetener vs ecosystem binding — Taro/uni-app precedent), product-compat strategy not naming governance.

### D17 tooling incident note (self-recorded, edit-safety #27 family)

- First append attempt died on a mismatched heredoc terminator (open `D17EOF` / close `EOF`): the unclosed heredoc swallowed ALL following commands (file writes included) into decisions.md. Recovery: git checkout of the single file (last commit state verified first), redo via edit/write tools. Standing rule reinforced: multi-file command sequences MUST NOT chain big heredocs; file content goes through write/edit, bash runs commands only.

## D18: CefBackend pulled forward — Linux line goes straight to final form (2026-10-19, user ruling)

- **Move**: with this dev host on Ubuntu 20.04 (wry/GTK4.1 path uncompilable — D16 transitional lane is moot HERE), the Linux container line skips the Wry transitional and implements **CefBackend directly as the first real WebViewBackend consumer**. WryBackend drops to a Win/Mac-platform slice (Linux wry branch retired per D16; no permanent dual path).
- **Bonus rationale**: contract checked against its hardest consumer first (multi-process/OSR/message-pump) — passing that makes the ten-method freeze real, not theoretical.
- **Dependencies stay pixi single-source (no apt, no sudo)**: gtk3 3.24.52 (conda gtk3 ships headers+.pc — the "dev" split is a Debian habit, conda doesn't have it), cmake 4.4.4, ninja 1.13.2; verified in-env: pkg-config sees gtk+-3.0, conda cmake shadows system cmake (3.31 leak closed). D11 philosophy extended: system-level build deps belong in pixi.lock too.
- **Spike first-verify list (CEF runtime realities, recorded as risks)**: (1) runtime .so completeness (X11 composites/GBM/ALSA — CEF distro bundles Chromium libs; missing ones land in pixi as needed, enumerate via ldd at boot); (2) sandbox helper SUID — standard --no-sandbox posture for containerized/dev hosts, recorded as deliberate: our SECURITY sandbox lives in omnilet layer (D8/D5-add5), CEF's process sandbox = its internal knob not our promise; (3) OSR damage→texture path shape for WebViewParent payload convention (D12-add4 card 2 payload ②).
- **Consequences**: container-core-wry slice REBRANCHED (wry-dependent tasks parked for Win/Mac slice; pure-logic tasks sandbox/demo/protocol stay in play); next planning unit = cef-backend slice (propose→apply); Wry spike question (winit vs tao) re-attaches to whichever backend lands first on a given OS (CEF path needs winit/tao anyway for the window).


## D19: cef-backend slice findings evidence log (2026-10-20, T1-T10 landed; research-artifact entry like D4 — not a decision)

- **glibc / runtime set**: Ubuntu 20.04 (glibc 2.31) + CEF 154 dist coexist — measured, no 2.34 wall for CEF (that wall was WebKitGTK/libsoup-specific, D16). The ldd closure (30+ .so) and desktop-minimal sufficiency live in SDD CEF-04; the conda webkit2gtk-4.1 route is formally dead (CEF-04 boundary).
- **pump numbers**: external-pump shape (CEF-01) — frame arrival measured within the lifecycle example's 40×2ms `pump_drive` bound; **contract extension slots actually exercised**: WebViewBackend gained `pump_drive`/`pump_timeout` (omnilet-webview lib.rs:119/123) — the ten-method freeze plus two pump slots, decided by D18's hardest-consumer measurement, not paper.
- **behavior findings**: `ExecuteJavaScript` dead under headless OSR (SDD CEF-07, canary-proved); OSR black-frame signature = whole-frame alpha=0 (SDD CEF-08); `cef_response.mime_type` bare-type contract (PIT-1) + no URL-escaping inside file content (PIT-2).
- **contract lane authority**: SDD CEF-01..09 is the single source of truth for landed behavior; this entry is an index — numbers/pump shapes are NOT duplicated here to prevent drift.

## D20: T7 injection-leg routing = make the already-wired V8 registration work (2026-10-20, user-adjudicated one by one; 1 card)

- **Ruling A (narrowed definition)**: no new injection route — the official message_router's renderer side already uses **native V8 registration** (`v8_value_create_function` + `window.set_value_bykey`, confirmed by reading message_router.rs:1519+ locally), and `OmniletRph.on_context_created` already forwards callbacks into the router (bridge.rs:117). T7's job = pin down by probe why "cefQuery never appears" (callback not fired / set_value silently failing / the original canary probe was wrong); fix it and the gate goes green.
- **Rationale (mainstream lineage)**: CEF's official router, Electron preload, Tauri v1 init-script, Android addJavascriptInterface — every mainstream player's first leg of JS goes through platform-hook injection; a pure URL bridge face (B) has no mainstream precedent (Tauri v2's fetch is transport only; the facade still relies on injection).
- **Downgrade plans (written down)**: if probes prove V8 registration unworkable in this combination → **B**: fetch transport + facade-vocabulary protocol-level remodel (api-interface-design track); **C** (injection via response-supply rewriting) conflicts in principle with D8's whole-package signature integrity — name kept, not recommended.
- **Impact**: one round of bridge.rs probing; if A works, T7 acceptance (demo storage round-trip) flips green directly, DSL/H5 contracts unchanged.
- **Outcome (2026-10-20, 6f18578)**: A confirmed end-to-end — probes showed cefQuery was installed all along (the old "not present" reading came from probing through the DEAD frame-execute leg); the real blockers were the wrapper's BOTH-callbacks requirement (PIT-3) and eval's null-output-slot short-circuit (PIT-4). T7 acceptance green: bridge_hits=3, echo_roundtrip=true. Downgrades B/C unused; eval result-channel (JS value back to browser) stays as the T7+ WebviewEvent extension work, not a blocker.

## D21: compile-side first-slice adjudication bundle — reactive socket + mixed DSL vocabulary + cross-target delta placeholder + library API entry (2026-10-21, user-adjudicated one by one; 3 cards + 5 form micro-rulings)

- **Background**: brainstorming kicked off the compile-side D5 track; research artifacts = docs/reference/{mpx,glass-easel,kbone,remax}.md (four profiles) + dsl-design-space.md (nine-axis comparison; source-level SHA evidence, uni-app v2/v3 generations measured separately).
- **Card 1 — reactive engine = B, swappable socket**: the engine is orthogonal to the syntax family (mpx running MobX under Vue syntax is the precedent + @vue/reactivity is itself a standalone package). Socket = a three-primitive interface (watch registration / dirty-marking on write / turn notification) with a constant facade vocabulary (reactive/ref/computed/watch); the standard tier plugs in the Vue engine, the lite tier a minimal signal set (later slice), future tiers may rewrite natively (uni-app x precedent). Discipline: an engine swap's semantic-reduction table must be written down and enforced at compile time — no silent crippling (mpx's defineProperty reductions are the positive teaching case). No reopen condition — the socket definition IS the three primitives; widening scope needs a new adjudication.
- **Card 2 — attribute-dimension cross-target syntax = A, not yet**: file overrides (D9) carry MVP cross-target deltas; the copy-drift tax of "one word differs" has not been experienced firsthand, so no syntax tax prepaid. Trigger written down: when drift cost > syntax cost, open a new adjudication; the ol: slot stays reserved.
- **Card 3 — compiler interface = A, library API first + thin CLI**: compileProject(entry, {target}) is the sole main entry; golden tests call it directly, no spawn (same philosophy as the container side's cef_lifecycle); the CLI parameter table is marked "not frozen, finalized after the pipeline settles".
- **Form micro-rulings ×5**: 2a mixed mounting (v- core + ol: extensions + three anti-ugliness disciplines: vocabularies mutually exclusive / ol: never invades the base domain / vocabulary intersection turns CI red; **reopen condition = a major-version refactor with explicit need**, user-added clause); 2b @tap as the primary word + bindtap alias; 2c one-way data flow written down; 3' lifecycle keeps WeChat's original names; 4' .omnilet primary + .vue compatible input.
- **Engineering red lines (dredged up by research, not rulings but admitted to the ledger)**: dead-code elimination must precede any Babel downleveling (mpx's regenerator breaking static elimination, evidenced); the "output has zero #ifdef" invariant is an ordering guarantee, not a placement guarantee.
- **Impact**: dsl-spec.md revised in the same slice (§1 three leftover debts cleared + three-primitive interface section + ol: naming section + trigger records); omnilet-jsengine crate contract gains the three-primitive traits; the first slice's scope unchanged (ultra-thin sample, acceptance = structure + simulate + one manual pass). Next = design presented section by section → spec written → writing-plans.

### D21 same-day amendment (extension form — user challenged post-ruling, research reversed it)

- **Reverses** D21 form micro-ruling 4' (.omnilet primary + .vue compatible): source form becomes **per-page standard split files** (`index.html/ts/css/json + app.json`), no dedicated extension at all.
- **Evidence**: self-invented extensions survive only with a dedicated IDE-plugin team behind them (.vue→Volar, .mpx→mpx-vscode, .svelte→svelte-vscode); .ux (QuickApp) tooling pain is public; .cml died with its author. Taro proves .tsx-level standardness eats the whole tooling world for free. WeChat native is split files — zero migration surprise, AI corpus maximum, output shape 1:1, pipeline drops the SFC-unpack stage.
- **Unaffected**: D10-1 (vocabulary = Vue family) never ruled file form; D21 mixed-vocab v-/ol: ruling, events, one-way, lifecycle all stand. dsl-spec.md rewritten to v0.2 accordingly (§1 split-form + vocab + one-way + socket facade + lifecycle; §5 override rule generalized to all four file types + IR-order red line restated).


## D22: slice2 web/container adjudication bundle — honest hypothesis downgrades + D15-4 reconciliation (2026-10-26, user-adjudicated one by one; 6 cards, all A)

- **Background**: after slice2 brainstorming the spec landed (2843d89); team-mode 4-axis hostile review (arch-consistency / hypothesis-killer / bridge-live-fire / test-honesty, all ultrabrain); overlapping findings consolidated into 6 adjudication cards walked one by one; another ~20 MED/LOW items folded directly into spec revisions without adjudication.
- **Card 1 — v-for splitting = A, three-row parameterization**: splitDirective's hardcoded wx:for-item/wx:for-index now read from the rule-table row (defaults = current strings, WeChat output byte-identical); the hypothesis conclusion is honestly downgraded to **"zero kernel behavior change + one row-field extension"** (spec §0/§2 rewritten in sync; the literal "zero kernel changes" no longer written). The review proved the second table exposes hidden coupling — the D5 hypothesis experiment worked as designed.
- **Card 2 — D15-4 reconciliation = A, self-contained + version guard**: the web package carries its own runtime (a bare browser has no injection surface — the only viable path); the version-mismatch line of defense = the envelope's minEngineVersion field (format ruled in D8-1; the container validates it at load from this slice on); the D15-4 injection model is scoped to the **container-native lane** (the cef bootstrap injection surface), not applicable to static-package consumption; decisions records this as the ruling, D15-4's original text stays untouched.
- **Card 3 — rpx web conversion = A, px-anchored basis**: 1rpx = 0.5px at a 375 viewport, fixed; dsl-spec §4 row 55 changed in the same round (vw/rem keep a reopen trigger); the conversion logic lands in the css generator (rule-table-row driven, basis fixed and recorded).
- **Card 4 — container assertion mechanism = A, echo mode + honest downgrade**: the eval result channel does not exist (lib.rs:499 hardcodes null — D20's deferred item is not repaid early); assertions = pixel lane (non-blank frame) + DOM state read back via bridge echo (cef_lifecycle:123-143 is the proven pattern); red-line 3 downgraded from "text readable" to "non-blank + DOM probe"; "text readable" hangs on the eval-channel reopen trigger.
- **Card 5 — browser tier = A, two layers**: web-vendor bare-vm unit layer (device-detach mode, the daily gate) + Playwright formally wired (devDep + install + proxy routing; one-off ~0.5 task booked as risk debt); this slice's acceptance includes a real-browser tier green (honoring the "zero manual IOU" promise).
- **Card 6 — @tap.stop = A, declare unsupported + register**: the spec states outright "web v1 event modifiers unsupported", deferred minors + reopen trigger (when a fixture need appears → add a rejection gate or a tStop row field); the silent-loss window is registered in writing, not repaid early.
- **Impact**: spec 2026-10-26-slice2-web-container-design.md fully revised (6 cards + items folded straight from the review: probe surface moved to omnilet.storage, responder exactly-once reply, storage directory moved out of the serve root, main.rs [MOD] attribution, manifest generator attribution, onLaunch one-time home mount, hash-pin same-source dual-target tests, cross-table isolation grep probe); dsl-spec §4 same round; writing-plans takes the revised spec as input.

## D23: Agent-governance program adjudicated — full toolchain port + repo-wide English migration (2026-11-06, user-adjudicated one by one; 15 cards incl. 4 expert-panel conflicts)

- **Context**: full predecessor-governance comparison (.refinfo MediaServo / remote_control_host_computer / VisiaEngine) walked as 11 adjudication cards; expert-panel review (5 roles, sequential track, 19 findings: C0/H4/M9/L6) surfaced 4 conflicts, adjudicated as cards 12-15. Complete record lives in `.sisyphus/plans/agent-governance/proposal.md` (adjudication table + panel summary + re-sequenced batch skeleton).
- **Headlines**: full VE-style layered toolchain port (dispatcher + six layer generators, single-source sync/check, neutralization gate); opencode adoption narrowed to mcp segment (12-A — no instructions generator exists in any blueprint); server-github deleted + npm pins locked (3-B); CI governance step on BOTH jobs, materialize-then-gate (4-A/15-A); CMake version from Cargo.toml + FATAL guard (5-A); hosts = Qoder + opencode only, Qoder rule-face PROBE precedes layer shape (6-A + F16, predecessor D35 discipline); pre-commit + CONSTRAINTS.md (7-A); pixi ci/ci-all + python>=3.10 in deps, no fallback chain (8-B/13-A); TRIGGERS.md + inoperative skill labels (9-A); omnilet.sh thin passthrough (10-A).
- **14-B (repo language)**: FULL-REPO English migration — Chinese lives in AI sessions only. Whitepaper gets an EN primary with the ZH verbatim original archived; THIS ruling is the dated D2 addendum (user-voiced, not a silent edit). New memory entries written in English from D23 on; D1-D22 titles+bodies undergo a one-time translation surgery with diff/numbering/ref-assertion protocol (F10). PolyOrch submodule untouched (outside repo boundary). Language gate joins the check chain.
- **Landing**: proposal.md + design.md + tasks.md all complete (2026-11-06, second-pass panel review applied); implementation pending user go; ~5 batches (port → sources+stop-bleeding → hosts+commit-gate → task surface+front door → skill audit+English migration+closeout), each independently stoppable, compile-side mainline preempts at any boundary.
- **Deferred (explicit, never silently dropped)**: serena; CodeBuddy/Trae/claude/cursor enablement; CMakePresets lanes; mdBook; devcontainer; PolyOrch cross-repo memory refs; JS version surfaces; check_promises/check_docs_links ports (P2 register, re-adjudicated when each surface lands).
## D24: Machine anchors bind to stable ids, never to doc wording; contract-doc living face is the EN primary (2026-11-11, user-adjudicated one by one; governance walkthrough cards 1-4)

- **Trigger**: batch 5.3 rendered `docs/dsl-spec.md` in English and `compiler/src/diag.test.ts` went red on a defect-free artifact — its cross-check was bound to Chinese wording twice (`cells[0].includes(entry.form)` to derive ids, and `expect(e.message).toBe(rows[i][1])` asserting the compiler's Chinese copy equals the spec cell). Root-cause class: edit-safety #28 (a check greping translatable prose dies silently when that prose moves).
- **Card 1 (no push)**: 14 local commits (7 compile-side 2026-10-28 + 7 governance 2026-11-09) stay local-only by user choice; the single-copy risk is knowingly carried, 5.6's remote drift experiment stays blocked.
- **Card 2 (CI promise downgraded to fact)**: the sole remote is gitee and no `.workflow/` (Gitee Go) exists, so `.github/workflows/ci.yml` has never executed anywhere. Ruling: keep the file, document the gap honestly — the enforcement face is "pre-commit hook + local full sweep (`pixi run ci-all`)", the drift experiment moves local (`--no-verify` planted drift → `ci-all` must red → revert), and the missing executor is registered as an environment decision (GitHub mirror / Gitee Go both remain open options). Note the compounding evidence: the red in Trigger was exactly the class the never-running `js` job would have caught.
- **Card 3 (stray in-flight work)**: slice-2 Task 9 (first Playwright tier: config + `web-behavior.test.ts` + pin + vitest exclude) is run first and committed only on a real green; running it is authorized, editing it is not; if red, report and re-adjudicate.
- **Card 4 (the anchor fix, option E)**: (1) dsl-spec §2 gains a language-neutral **`Id` column** and that column alone is the doc↔code anchor — no future translation can break it; row set + order are still read from the doc, so T9's "the derivation IS the pin" stands unmodified. (2) **Copy source reverses**: `compiler/src/diag.ts` becomes the single source of the Chinese user-facing diagnostic copy (product output aimed at Chinese DSL authors, never documentation prose); the doc's Why/Replacement columns are English descriptions. The verbatim-equality assertions are replaced by structural ones (id equality + non-empty columns), and the re-anchored check was breakage-probed: renaming one id in the doc turns it red naming that row, restoring turns it green. (3) **Pair semantics refined, not reversed**: a `.zh.md` archive is the frozen migration-time original (authoritative for what was actually said at that date); the EN primary is the living face that subsequent decisions edit — content changes to the whitepaper pair still require a ruling first.
- **Boundary**: applies to doc surfaces read by executable checks. Product-facing Chinese (compiler diagnostics, DSL author wording, runtime rule tables) stays Chinese and stays outside the language gate's scope (unchanged from batch 5.4).
- **Rejected**: reading the zh archive as the machine face (pins a gate to a file that must never evolve, against 14-B); bilingual cells (human cost, enforcement still manual); dropping the doc cross-check (overturns T9 and loses the doc↔code tie); rolling back the dsl-spec migration (reopens GRACE, special-cases one file of seven).

## D25: Agent-governance parity — full toolchain port from the reference lineage (2026-12-14, user-adjudicated one by one; 18 cards)

- **Scope**: bring the agent layer to parity with `.refinfo/MediaServo` (the lineage this repo's
  toolchain came from), borrowing three mechanisms verified in `.refinfo/ms_rtc` (hub precedent) and
  `.refinfo/PolyOrch` (build orchestrator). Documents: `.sisyphus/plans/agent-governance-parity/`.
- **Method**: reference audit → gap register R1-R63 → 10 adjudication cards → five independent
  read-only reviewers → two re-review rounds → 18 rulings. Every reviewer claim was re-verified
  against disk before it entered a decision; three were wrong as written and kept as such in
  `review-panel.md`.
- **Card summary (ruled one by one)**:
  - 1-A role layer: 9 roles + 5 team intents + quota, rendered to both agents faces
  - 2-A config v2: `hosts[]` with surfaces, generated paths derived, readerless list deleted
  - 3-A resident split: `edit-safety` 45.8k → 13.9k resident + 38.0k on-demand cases; three new
    on-demand rules; always-on annex; budget gate
  - 4-A six structural gates (docs links / numbering / promises / memory index / no-parent / scripts)
  - 5-A skills: 17 ports (13 operative, 4 console-track inoperative), `repo-triage` merged
  - 6-A tooling tests + ruff + watchdog
  - 7-A independent from the submodule's layer (no inherit) + drift report + namespace doc
  - 8-A commit-time gates: message shape + memory disposition
  - 9-A MCP depth: real handshake probe + serena seat (playwright seat deferred by F4-A)
  - 10-B env: Windows front door + supply chain; multi-platform manifest deferred to the winmac-wry slice
- **Review forks**: F1-A cap on the instructions list only (18k/17k, the wider set was arithmetically
  unreachable), F1b-A same scope confirmed, F2-B keep the `type(scope):` gate (it is this repo's own
  written convention), F3-A split by irreversibility cost, F4-A playwright seat stays off with its
  launcher fixed, F5-B rotation with thresholds that fire, F6-A keep all 17 skills,
  card 18-B merge docs-links + promises into `gate-prose`.
- **Landed measurements**: resident 24 228 → 17 010 tok; `ci` 5 → 16 members; skills 23 → 40;
  roles 0 → 9; MCP enabled seats 1 → 2 (codegraph + serena, both answering a real `tools/call`);
  unit tests 0 → 52. `cargo-deny`'s first run cleared four advisories by lock bumps, not exemptions.
- **Deviations recorded rather than skipped**: T2.3 superseded (the digest gate already enforces it);
  T4.1 model aliases omitted (not probe-verified); T9.3 re-scoped to a predicate (the ledger's
  C-checks are not self-contained); `design-library` data payload deferred with the console slice.
- **Consequence**: the governance layer is now the enforcement face (hook + `pixi run ci-all`), and
  every gate carries a planted-red proof in the commit that introduced it.

## D26: MCP seats trimmed to the three that are used; playwright seat switched ON (2026-12-14, user ruling)

- **Trigger**: the host MCP list showed six entries with three `Disabled` and no repo record of what
  they were. Two of the three came from the reference lineage's wrappers and one was a remote search
  endpoint, none of them reachable from the repo's single source.
- **Ruling (user)**: the playwright seat must be usable; `local-openspace`, `local-postgres` and
  `websearch` may be removed.
- **Removed**: `local-openspace` (a 95-line inherited wrapper that `npm install`s `openspace-mcp` on
  first run — an unpinned install at startup, the exact shape review #16 forbids, and it was never
  enabled), `local-postgres` (needs `POSTGRES_MCP_CONNECTION_STRING`; this repo has no database until
  the console slice, so it could only ever be a disabled line), and the `websearch` remote entry
  (proved redundant: a live query answered while that entry was `enabled: false`, so the tool is
  OpenCode's own, not the MCP's). Both dead launchers are deleted with it.
- **Switched on**: `local-playwright` moved INTO `.agents/mcp.json`, so the host entry is generated and
  `gate-mcp` probes it like the other two — 25 tools and a real `browser_find` answer, not just a
  process start. `scripts/mcp-servers.json` keeps the pin (`@playwright/mcp@0.0.82`).
- **Supersedes** review fork F4-A's "seat stays off": that fork was protecting against citing an
  unproven browser TEST tier, and the seat's ability to answer was never the problem. **D24 card 5
  still stands** — the browser test tier stays labelled unverified until a green run, and enabling the
  seat does not launder it.
- **Consequence**: three seats on the same source→generate→gate path, `mcp status`/`mcp setup` cover
  all three, and the host no longer carries hand-maintained MCP entries that no gate could see.

## D27: Whole-repo English boundary — scope widened from "tracked prose" to every tracked byte (2026-12-14, user ruling)

- **Trigger**: a standing constraint was requested — the project is English throughout, Chinese only
  in AI-session interaction. That boundary already existed as C4 (D23 ruling 14-B), so the real
  question was not "add a rule" but "how far does the existing one reach".
- **Measured gap**: `language-gate` scanned 192 files and its predicate was `*.md` under `docs/`,
  `.agents/` and the root only. Outside it sat four live surfaces: `crates/omnilet-container/SDD.md`
  (62 of its 83 lines Chinese, while AGENTS.md calls it the single source for CEF behavior),
  `compiler/README.md` (the human-review runbook), `.sisyphus/plans/` (C4 has named plan artifacts
  since D23, and the gate never read them), and 38 Chinese comment lines across `compiler/**` plus
  `crates/omnilet-patch`.
- **Ruling (user, option A)**: amplify C4 in place rather than add a second convention, and widen the
  gate to match the wording — one rule, one enforcement face. A second entry for the same boundary is
  how a settled question reopens (C3).
- **Landed**: C4 rewritten with five functional exception classes named; `language-gate` corpus
  192 -> 359 files (`crates/`, `compiler/`, `.sisyphus/` + comment lines in tracked source/config,
  with a `shortcut:` note for trailing comments); `gate-prose` keeps the narrow `prose_files()`
  corpus, because a probe over the widened set produced 47 findings on records that are correct AS
  records (PIT-9's class); SDD/README/plans/38 comments translated, with ids, dates, hashes and
  measured assertions preserved.
- **Corrected in passing**: `SDD.md` cited `examples/cef_lifecycle.rs`, which does not exist (real
  path `crates/omnilet-cef/examples/cef_lifecycle.rs`) — invisible for two months because `crates/`
  was outside every gate's corpus.
- **Kept Chinese, by class**: compiler diagnostic copy (79 lines, product output for Chinese DSL
  authors), skill trigger phrases (the routing function), ledger ruling quotations, the 17 dated
  profiles + dated snapshots + `.zh.md` originals, and the product name 万应.
- **Proof**: one planted red per new leg (a Chinese line in `crates/**/*.md`, a Chinese `//` comment
  in a `.rs`) each returns rc=1 and the restore returns 0; language-gate 359 files green, gate-prose
  192 files green, compiler suite 235/235, ci-all 16/16, resident budget unchanged.

## D28: Docs tree reorganized — plans get one home, one shape, one status source (2026-12-14, user-adjudicated one by one; 6 cards)

- **Trigger**: the docs tree was asked to be tidied against the sibling project's model
  (`.refinfo/ms_rtc/docs`, whose rule set is `.agents/shell/docs-convention.md`, C45). The living
  documentation itself was not the problem — the plans were: three homes, two naming laws, two shapes.
- **Measured before ruling** (2026-12-14): `.sisyphus/plans/` 18 tracked files / 2367 lines in
  slug directories carrying proposal+design+tasks; `docs/superpowers/` 4 tracked files / 1542 lines
  in date-prefixed single files; `.omo/plans/` 9 untracked shadow copies, of which 3 had diverged
  from `.sisyphus` (which was the newer side every time); `status.md` anchored the "Playwright tier
  never ran green" statement on `.superpowers/sdd/**`, a directory whose own `.gitignore` is `*`, so
  no clone could read it. Checkbox counts already disagreed with reality: parity showed 3 unchecked
  against a recorded 59/59 green, compile-slice1 showed 0 unchecked against an open human-review tier.
- **Rulings (user, one by one, all six walked as cards)**:
  - F1 shape = **B'**: one `PLAN.md` main document, `design.md` / `tasks.md` / `evidence/` only as
    attachments when length earns them; three co-equal documents may not be created again.
  - F2 language = **A**: the four Chinese legacy plans move verbatim and join a permanent record
    exemption; **new plans are English** (C4 unchanged, no new exception class for future writing).
  - F3 naming = **B**: directory = slug, no date prefix; the date lives in the index and the header.
  - F4 archiving = **B**: delivered plans `git mv` into `docs/plans/_archive/`; "delivered" is judged
    by the status header and the index table, **never** by checkbox counts (they are a progress bar).
  - F5 tool directories = **B**: delete `.omo/plans/` shadow copies, distil slice2's never-green
    statement into its plan directory, revoke the `.sisyphus/plans` tracked exception.
  - F6 `docs/agents/` = **A**: leave the single file; build `docs/modules/` once, when the A15-A20
    design documents land as a family rather than moving one file twice.
- **Why the reference model fits**: PEP / Rust RFC / ADR are one artifact with a status field; Kubernetes
  KEP is a directory with a `README.md` main document plus machine-readable metadata plus optional
  design attachments; OpenSpec's three co-equal files exist because its tooling writes each one
  mechanically — a tool contract, not a reading contract. Every system has one canonical document.
- **Mechanism chosen (stricter than the ruling's minimum)**: the language-gate exemption covers
  `docs/plans/_archive/**` plus a frozen one-line-per-file list of the four migrated documents, so
  live plans stay gated and "new plans are English" becomes a machine fact. `gate-prose` excludes
  `docs/plans/**` — plan records cite the counts and paths of the day they were written, and live
  plans cite paths that do not exist yet (same measured basis as D27's 47-finding probe).
- **Ordering (load-bearing)**: gate admission lands BEFORE the records move. Doing it after means the
  move commit is red, and the fix available at that moment is weakening a gate.
- **Plan of record**: `docs/plans/docs-tree-reorg/PLAN.md` — itself the first plan in the new shape;
  three slices (gate admission / the move / cleanup+closeout); execution gate **not opened**.
- **Not done here (declared, not implied)**: no plan text rewritten or translated; C10 (placement
  matrix) lands with the gates that enforce it; `docs/agents/` untouched; `.omo/run-continuation/`
  untouched; the parity plan's 3 unchecked boxes recorded as an open item rather than resolved.
- **Amendment 2026-12-14 (four-role panel + two more cards)**: the panel reviewed the plan and returned
  1 fail / 3 pass-with-conditions, 17 merged findings after dedupe. Two were structural and went back to
  the user as cards:
  - **F-A (ruled A)**: the record exemption is a **named list of three files**, no `_archive/**` wildcard
    (a wildcard would legalize any future Chinese plan the moment it is archived, breaking F2 inside one
    release cycle). Measured CJK characters: compile-slice1 plan 1963, its design 2334, slice2 plan 3952,
    slice2 design **0** — so three files, not four. Second half of the ruling is a writing rule: plans
    cite ruling ids (D-numbers) instead of pasting Chinese text; the original words live in this ledger,
    which is already a FUNCTIONAL file.
  - **F-B (ruled A)**: the prose corpus exclusion covers **plan directories only**
    (`docs/plans/<slug>/**`); `docs/plans/README.md` and `docs/README.md` stay inside the corpus. The
    exclusion that landed mid-review (`a164f9c`) was the right motive at the wrong scope — it un-guarded
    the one live file in the new home.
- **Panel findings that changed the plan's substance** (v1 -> v2): five program directories would have
  arrived without a `PLAN.md`, leaving the "status header" half of F4 with no home; `.superpowers/sdd`
  holds 454 lines of per-task reports that are **not** regenerable, so they are moved rather than distilled;
  `scripts/mcp-cli.py:10` and `scripts/skills-links.py:18` cite `.omo/plans/2026-10-28-*.md` paths that have
  never existed in this repo (a dead pointer, not a reason to keep the shadow copies); the resident budget
  had 214 tok of headroom, so the placement matrix goes to `docs/AGENTS.md` (on-demand) and `conventions.md`
  gets a four-line pointer; and the plan's own acceptance arithmetic was wrong (moving files inside `ROOTS`
  is count-neutral, not minus 18).
- **Revised plan of record**: `docs/plans/docs-tree-reorg/PLAN.md` v2 carries the disposition table — every
  merged finding mapped to the step that closes it. Execution gate still **not opened**.
- **Corrected by v3 (2026-12-14, after a second four-role panel; all four returned fail on v2)**:
  - The v2 rescue step was built on `.superpowers/sdd/**/*.md` (8 files, ~454 lines). Those files vanished at
    17:05 inside the review window; the directory is gitignored, so nothing in git can show or restore them.
    PIT-17 records it. The fact they supported — the Playwright tier never ran green, with its measurements —
    already lives in `status.md` item 6 and needs no external file.
  - Exemption, stated once and correctly: a `RECORD` class of **three exact path literals** wired into
    `language-gate.main()` (list + branch + `exempt` dict + summary), **no `_archive/**` wildcard**; prose
    exclusion covers plan **directories** only, so `docs/plans/README.md` and `docs/README.md` stay in the
    corpus. Any sentence elsewhere in this entry implying a wildcard or four files is superseded by this one.
  - The index has **eight rows** (4 live + 4 archived; this plan is one of the four live). The five new `PLAN.md` headers belong to
    the five program directories, including the two archived ones — v2 named the two directories that already
    arrive with a `PLAN.md`, which would have overwritten a 995-line record.
  - Operations total **29** (22 `git mv` + 5 headers + 2 indexes); the budget measures 17 824 / 18 000
    (176 tok), not 17 786 / 214.
  - `.omo/plans/container-core-wry/design.md:35` holds the only verbatim copy of a user ruling; it is appended
    to the D9 entry before the shadow copies are deleted. The RECORD list stays at three.
- **Third card set, same day (ruled one by one, all A)**: **R1** the three RECORD files accept English edits
  only from 2026-12-14 (the exemption covers what was written, not what will be written; a new quotation goes
  into this ledger, never into a plan). **R2** `agent-governance` is archived as
  `superseded by agent-governance-parity` with its 14 open boxes left untouched — 10 were completed by the
  later programs, 1 was downgraded by D24 (the CI drift leg has never run), 1 awaits the user's whitepaper
  pair review, and 2 are scope guards ("crates untouched", "TS sources untouched") that no one can tick.
  **R3** the two shipped scripts citing `.omo/plans/2026-10-28-*.md` lose the citation instead of gaining a
  replacement document: those files never existed here, and each docstring already states the rules it cites.
  Net effect on the plan of record: `docs/plans/` holds 4 live + 4 archived directories, still eight index
  rows.
- **Fourth card set, same day (ruled one by one, both A)**: **C1 landing shape** = three commits (S1 gate
  wiring, S2 the move, S3 cleanup), each carrying its own proofs, because this program's two failure modes —
  a gate judged wrong and files moved wrong — need separate evidence to localize. `revert` granularity is the
  second reason; PIT-13 (a lockfile that never got staged, development tree green / clone red) is the
  precedent against doing it in one commit. **C2 evidence placement** = all 8 recovered files into
  `plans/slice2-web-container/evidence/sdd/`, with the plan header plus the index as the only status source;
  a `progress.md` promoted to a plan root would be a second status surface, which is the defect F4 exists to
  remove.
- **Fifth card (F-A2, ruled A, 2026-12-14, found during S2 execution)**: moving the 8 slice-2 evidence files into
  the repo turned `language-gate` red on 64 hits — they are the Chinese task briefs and reports of that round,
  and no ruling had said which class they belong to. Ruled: they join `RECORD` **by name**, bringing the list to
  eleven files (three plans + eight evidence), and an evidence directory never inherits the exemption — a new
  file in it must be named in the same commit. This is the first gap three review panels could not see, because
  they simulated the move while the evidence was still untracked and therefore outside every corpus.
- **Program closed 2026-12-14**: S1 `8bb848e`, S2 `79da79b`, S3 `4be2a0a`, accepted on a fresh clone of `4be2a0a`
  (`agent-sync` + `ci` = 23 checks green, 8 `PLAN.md` resolved under `docs/plans`). `language-gate` 449 files with
  **11 record** / 18 historical; `gate-prose` 190; tracked tool state = `.omo/omo.jsonc`; resident budget
  17 978 -> 17 125. The plan moved to `docs/plans/_archive/docs-tree-reorg/` in the same commit that closed it.
- **S1 landed 2026-12-14** (commit 1 of 3): `language-gate` gains a `RECORD` class of three exact paths and a
  `record` counter in its summary line; `prose_files()` now excludes plan **directories** only, so
  `docs/plans/README.md` and `docs/README.md` are back inside the prose corpus. Proofs, each run in place
  before the commit: a Chinese line in a live plan directory -> rc=1; the same file admitted by name ->
  rc=0 with `1 record` in the summary; a broken link in `docs/plans/README.md` -> `gate-prose` rc=1.
  Baseline unchanged at 360 scanned / 192 prose files.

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

### D24 note (2026-12-14): card 5's condition met — the browser tier ran green

- `playwright test` 6/6 in 3.6 s and vitest 235/235 in the same tree; both logs are tracked under
  `docs/plans/slice2-web-container/evidence/`. The UNVERIFIED label is washed off per card 5's own
  condition, and the tier may now be cited as proof.
- The 2026-11-11 cause recorded here ("`/tmp` turned read-only") was wrong: the real causes were
  Playwright 1.52's ESM loader deadlock under a `type: module` package, a 1.3 MB stub Chromium, and
  two ESM-shaped constructs in the spec. The bisect is in `browser-tier-blocker.md`.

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
- Re-review card 1/1 (duplicate setup hint): A — error message states problem; callers print hint once; pending go.
