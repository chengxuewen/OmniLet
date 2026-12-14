# SDD ledger — plan: docs/superpowers/plans/2026-10-26-slice2-web-container.md
# Branch policy (R1, slice-1 precedent): master direct commits, no worktree — user-consented flow.
# BASE for Task 1: 009a239
# Pre-flight scan (controller, 2026-10-26)
## Task-pair interface table
| Pair | Produces -> Consumes | Finding |
|---|---|---|
| T1->T2/T3 | forItem/forIndex row fields -> web.ts v-for row + splitDirective | consistent (names pinned in both) |
| T2->T4 | webTables export -> compileProject dispatch | consistent |
| T3->T4 | emitHtml/emitCss/emitManifestEnvelope/emitPageJsWeb/emitAppEntryJs -> compileProject web branch | consistent (signatures pinned in both texts) |
| T4->T6 | buildVendor(mode) call -> buildVendor(mode,target) T6 re-sign | noted in both texts (T4 carries interim call) |
| T5->T6 | facade words + evaluator exports -> dom-adapter/vendor-entry | consistent |
| T6->T7 | vendor-entry exports storage -> storage.ts dual-mode | consistent |
| T7/T8 | bootstrap wire format (bridge.rs:237-247) -> storage.ts probe + Rust handlers | consistent (both quote same wire) |
| T8->T9 | container proof loop verdict legs -> Playwright container leg expectations | consistent (pixel non-blank + probe=OK + echo) |
## Per-task self-consistency
- T1: test asserts both defaults and overrides; wechat.ts v-for row explicitly writes defaults (byte-proof) — consistent.
- T3: html.ts shell inlines template blocks (reconciliation note (a)); css basis 750 hardcoded; envelope last — consistent with spec §2/§3.
- T4: isolation probe greps compileProject source; rename probe = g100 zero-drift (weaker than literal mv-probe) — acceptable, Ruling: g100-diff IS the byte-identity proof for wechat.
- T8: registry-direct-call test may hit UI-thread constraint — plan pre-authorizes pure-function fallback shape. Consistent.
- T9: Playwright first wiring — devDep+install route specified; proxy lessons cited. Consistent.
# Scan verdict: CLEAN (1 pre-ruled item above)
Task 1: complete (commits 009a239..0fbee8d, review clean) — oracle PASS/APPROVED; minors: (1) ?? empty-string pass-through observation, schema minLength guards JSON path, (2) forRow golden redundancy cosmetic. Both deferred.
Task 2: complete (commits 0fbee8d..f763acb, review clean) — oracle PASS/APPROVED; deferred minors: (1) report/commit "33 rows" actually 30 (fix in T3 turn), (2) compileProject grep-probe is T4 scope per pre-flight ruling, (3) brief wechat.ts line ref stale. Note: P5 golden-namespace probe landed as gates web-variant.
Task 3: complete (commits f763acb..4e3fd33, review clean w/ findings routed) — oracle PASS/APPROVED. MEDIUM: emitPageJsWeb 5-line copy of emitPageJs -> 1-line forward fix RIDES T4. LOWs: css.test g021 comment stale (rides T4); emitAppEntryJs dual export site (T4 imports from appjson.ts); </script escaping contract must land with T4 real-content threading. T4 hand-off REQUIRED: page-js script wiring in shell (emitHtml signature or caller appends), template blocks get real page trees + escaping decision. Envelope hash independently verified (sha256('x') match). g021 input-shape correction accepted (css fragment is the only valid input for emitCss volume).
Task 9 (browser tier, Playwright): committed 2026-11-11 as UNVERIFIED — the tier was NEVER EXECUTED here.
Environment fact: /tmp went read-only mid-session; `playwright test` hung 550s with zero browser child
processes and an empty DEBUG log, and even `pnpm exec playwright --version` stopped returning. Chromium's
own library deps resolve (ldd: 0 "not found"), so the block is the toolchain/temp environment, not the spec.
Do NOT treat the browser-behavior legs (initial render / tap merge / detach freeze / localStorage /
container closed loop / invariant-6 leak check) as proven. Next session with a writable temp dir:
`cd compiler && pixi run pnpm exec playwright test` — green washes the label off, red is a real finding.

## 2026-12-14 — the label washes off (D24 card 5's condition met)

`cd compiler && pixi run pnpm exec playwright test` → **6 passed (3.6 s)**, and
`pixi run pnpm --dir compiler test` → **235 passed (235)** in the same tree. Both outputs are
saved beside this file (`browser-tier-green.log`, `vitest-235-green.log`).

The 2026-11-11 attribution to a read-only `/tmp` was wrong. Three stacked causes, all measured
(`browser-tier-blocker.md` has the bisect table):
1. Playwright 1.52's ESM loader path deadlocks under a `type: module` package — fixed by a `.cts`
   config plus a `tests/browser/` directory whose own package.json says commonjs;
2. the cached Chromium was a 1.3 MB stub and the headless shell was absent — the full build was
   downloaded and extracted, and the config pins `channel: 'chromium'`;
3. the spec itself had two ESM/await defects: `import.meta.url` (flips the file back to ESM) and an
   in-process `await import()` of an ESM module (same deadlock) — now `__dirname` and a real CLI
   compile in a child process. The artifact is still the real compiler's output.

One genuine spec bug surfaced on the first real run: the detach test clicked a button that
`detach()` legitimately removes, with an unbounded auto-wait, burning the 30 s test timeout.
The click is now bounded to 1 s; the product behaviour was correct (`host.innerHTML = ''`).
