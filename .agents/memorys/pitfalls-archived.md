# pitfalls — archive

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

> Rotation archive (card F5-B). Append-only; ids are never reused. Read here when the active ledger's pointer sends you.

## PIT-1: CEF Response mime_type carrying a "; charset=..." parameter → text/plain fallback (2026-10-20)
- **Symptom**: omnilet:// page load_end=200, all bytes delivered (read n=82), but rendered as a single-line 649px blob of tiny black text (HTML source shown as text), no background or styles
- **Root cause**: the `cef_response.mime_type` field accepts a bare type only (`text/html`); stuffing in `text/html; charset=utf-8` breaks MIME parsing and Chromium falls back to text/plain
- **Solution**: pass the bare type for mime; charset goes through the separate `Response::set_charset("utf-8")` (the method exists at bindings line 24386)
- **Verification**: `cef_lifecycle` OFFLINE-CONTENT proof green=true; frame bbox went from a single-line source dump to full-bleed green
- **Forbidden**: passing any parameterized (`;`-carrying) string to set_mime_type

## PIT-2: example wrote data:-URL-style %23 into a real HTML file → illegal CSS color, transparent background (2026-10-20, the true black-frame root cause)
- **Symptom**: after the supply chain was fixed (mime), the center pixel stayed (0,0,0) with whole-frame alpha=0 — the page "rendered empty"
- **Root cause**: `cef_lifecycle.rs` generated the demo page via `std::fs::write` with CSS `background:%2300aa44` — `%23` is percent-encoding for data: URLs; file content is never URL-decoded, so CSS received an illegal color → transparent body (under OSR, a frame with no background layer is alpha=0 black)
- **Solution**: use the real `#00aa44` inside file content; escape only URL strings (data: / navigate parameters)
- **Verification**: green=true pixel=(0,170,68), rc=0
- **Forbidden**: carrying URL-context escaping/encoding into file/string content; when debugging an empty frame, dump the whole frame first (ppm/PIL) and read what actually rendered before guessing at the pipeline

## PIT-3: cef-rs message_router cefQuery silently sends nothing if either callback is missing (2026-10-20)
- **Symptom**: window.cefQuery exists (typeof=function), calls throw nothing, eval ok — yet the browser side receives zero messages (bridge_hits=0)
- **Root cause**: RendererSideV8Handler::execute reads onSuccess/onFailure via value_bykey; with a key missing, V8 reads back undefined and hits the `is_function()==0 → return_exception` branch — once the exception is set at the handler layer, **the JS side only sees an undefined return, and a facade that ignores the return value silently drops the call**
- **Solution**: the facade passes BOTH functions on every cefQuery (a noop / onError-console suffices); see the D20 BOOTSTRAP_JS
- **Verification**: example probe matrix (raw call with both callbacks delivers immediately; the same-shaped call missing a callback sends nothing); acceptance hit counter
- **Forbidden**: guessing "optional callbacks" from upstream comments — the behavioral probe matrix is authoritative

## PIT-4: CefV8Context::eval with null output slots → false, no exception (2026-10-20)
- **Symptom**: eval of a long JS block returns ok=0 with exc=None, while short expressions in the same context succeed
- **Root cause**: in cef-rs `eval(code, url, line, retval, exception)` the retval/exception are Option slots; passing None yields a null pointer, and the C++ implementation treats a null out-parameter as an invalid call and returns false outright — nothing compiled, nothing executed, no exception set
- **Solution**: always provide Some(&mut Option<T>) containers for both output slots; discard the result when unused
- **Verification**: the ONLY change that flipped bootstrap eval from ok=0 to ok=1 was adding the retval container
- **Forbidden**: passing null to a C API's out-parameters to "ignore the return value"

## PIT-5: jsdom/browser-environment tests mask real-device crashes (2026-10-21, compile-slice1 T11, final review caught 2)
- **Symptom**: the behavior tier was all green under miniprogram-simulate (jsdom), but the artifact crashes on a real WeChat device — two jsdom masks: (1) an adapter zombie line `stop?.()` (jsdom has window.stop and swallows it; a real device throws ReferenceError before onUnload); (2) bare `process.env.NODE_ENV` in vendor (node has process; a real device explodes at load)
- **Root cause**: the test host's global set (jsdom/node) is a superset of the target runtime (WeChat JSC/V8 page environment); any assertion green under jsdom answers only for "what jsdom has", never for "what the real device has"
- **Solution**: environment-independent critical paths (vendor load, lifecycle hooks) get a **bare node:vm leg**: load in a global environment with no window/document/process and run created→detached once; assert missing globals via `typeof === 'undefined'` FIRST, then test behavior (see `compiler/tests/device-detach.test.ts`, dual legs dev+prod)
- **Verification**: `pixi run pnpm --dir compiler test device-detach` green + bite-probe: replaying the old bundle (the git object containing the zombie line) must go red (`ReferenceError: stop is not defined`)
- **Forbidden**: claiming an artifact "runs on real devices" with only jsdom/browser-host legs; before the human-review tier, every environment assertion must name its host environment

## PIT-6: Editor save-failure ghost errors — reported failure is unreliable (landed OR truly failed); verify on disk before any retry (2026-11-06, agent-governance session, three faces)
- **Symptom**: Write/SearchReplace returns failure while the write state is UNRELIABLE — two error faces ("save file failed, reason: unknown" and "the model made no changed to the file"), and "failed" may mean landed OR truly failed. Three faces in one session: proposal.md Write (reported failed, landed), decisions.md D23 + status.md batch (reported failed, landed), design.md Write (first call truly failed; retry landed but reported "no changed"). BATCH-2 ESCALATION (2026-11-06, tasks.md card checkoff): a "failed" multi-line replace landed ASYNCHRONOUSLY — the immediate follow-up grep saw the PRE-write state (both cards still unchecked), the write then materialized in full PLUS a leftover duplicate of one replaced line; so even on-disk grep right after a failure is not conclusive (delayed-write window), and a landed-but-partial replace can leave residual lines.
- **Root cause**: unknown tooling-layer glitch — the error return path fires even though the write succeeds. Not deterministic (same tools succeed on retry/elsewhere in the same session).
- **Solution**: on ANY save-failure report, FIRST verify on-disk state (grep the expected content, check mtime) BEFORE retrying; retry only when content is truly absent; NEVER blind-retry an append to an append-only ledger (duplicate-entry risk). Batch-2 amendment: because landing can be DELAYED past a first grep, the retry decision needs a Read of the target region (not grep alone), and any "failed" multi-line replace must be diff-reviewed for residual/duplicate lines once it turns out to have landed.
- **Verification**: this session — after each reported-failure call, on-disk grep confirmed truth: D23 present in decisions.md, agent-governance line at status.md L34, proposal.md 8.6KB present, design.md absent after face-1 (true fail) then present after retry ("no changed" face).
- **Forbidden**: blind-retrying a failed append without checking the file; reporting "not written" to the user without grep proof.

## PIT-7: pnpm .bin shims are shell scripts, not node entries — `node <shim>` crashes (2026-11-06, agent-governance batch 1, mcp-cli port)
- **Symptom**: ported tool ran `node node_modules/.bin/codegraph status` → SyntaxError at line 2 of the bin file (`# Resolve $0 through symlinks...`).
- **Root cause**: package-manager environment difference between repos — npm writes node_modules/.bin entries as symlinks to the JS entry (so `node <bin>` works), pnpm writes a `#!/bin/sh` shim wrapper; node reading a shell script is a syntax error. The blueprint repo used npm; this repo is a pnpm workspace.
- **Solution**: exec the .bin entry directly (`[binary, *args]`) — the shim carries its own shebang and is executable; Windows `.cmd` variants also exec fine via CreateProcess. Fixed in scripts/mcp-cli.py (status + index paths).
- **Verification**: `python3 scripts/mcp-cli.py status` now reports the server table (pin vs installed) and codegraph status cleanly, exit 0.
- **Forbidden**: assuming node_modules/.bin entries are node-readable across package managers; probe the shim form when porting node-adjacent tooling between repos.

## PIT-8: CMake MATCHES silently rejects POSIX character classes — `[[:space:]]` never matches (2026-11-06, agent-governance batch 2, CMake version single-source)
- **Symptom**: `if(_sec MATCHES "version[[:space:]]*=")` MISSed on text that plainly contained `version = ` — while the bare word `version` HIT and `"([^"]+)"` HIT in the same string.
- **Root cause**: cmake's bundled regex engine (cmsys::RegularExpression) does not implement POSIX bracket classes; `[[:space:]]` is parsed as a plain character class and never matches a real space. Measured on cmake 3.31.12 via a decomposed probe (bare / +class / `[ \t]` variants) — a modern version, so this is engine nature, not an old-version artifact. The failure is SILENT in one direction only: a never-matching class turns `MATCHES` guards into permanent false-branch paths (here: the FATAL guard would have fired on every configure, caught only because the verify pass ran).
- **Solution**: spell whitespace explicitly — `[ \t]` (quoted-argument `\t` unescapes to a real tab inside CMake strings); avoid `[[:alpha:]]`/`[[:digit:]]` family in MATCHES entirely.
- **Verification**: probe matrix on 3.31.12: `version[[:space:]]*=` MISS / `version[[:space:]]` MISS / `[[:space:]]` alone MISS / `version *=` HIT / `version[ \t]*=` HIT; repo guard rewritten to `[ \t]` with an inline NOTE, then configure green + perturbation proof (both directions: forward 0.2.0 propagates to CMAKE_PROJECT_VERSION, negative version-line-delete FATALs with the guard message).
- **Forbidden**: copying POSIX-class regexes from other tools' idioms into CMakeLists MATCHES without a live HIT probe; trusting a MATCHES-based FATAL guard that has only ever been seen failing (green-path proof is not enough — the CMake version card's first configure caught this only because verification ran both directions).

## PIT-9: A check that greps translatable prose goes red on a defect-free artifact — anchor machine checks on stable ids and structure (2026-11-11, batch 5.3 fallout, D24)

- **Bug class**: documentation prose carried three jobs at once — human description, machine anchor, and the product's user-facing copy source. Translating the doc (agent-governance batch 5.3) moved all three simultaneously and two compiler tests went red while the artifact itself was correct.
- **Root cause**: `compiler/src/diag.test.ts` derived canonical ids by testing whether the spec table's first cell *contained* the entry's Chinese `form`, and asserted the compiler's Chinese `message` was verbatim-equal to a spec cell; the header row was skipped by comparing against a Chinese literal. Nothing in the governance chain runs compiler tests, and the CI job that would has no executor (D24 card 2) — so the breakage reached a commit unobserved.
- **Fix pattern**: split the roles — a language-neutral `Id` column is the only doc↔data anchor; row parsing keys off structure (data starts after the separator row, never off wording); user-facing copy is authored in code where it is consumed. Then breakage-probe the re-anchored check (rename one id → red naming that row; restore → green).
- **Reusable lesson (boundary: any batch that edits prose in a file a check reads)**: before committing a prose translation/rewrite, `git grep` that file's name across executable bodies (tests, gates, CI, hooks) and re-anchor in the **same** commit; "the language gate is green" is not evidence the file is not machine-read, and a check that greps nothing passes vacuously (PIT-43 family / edit-safety #28, #34, #35).

## PIT-10: `git check-ignore` hides the very state a "tracked XOR ignored" gate must catch (2026-12-14, GOV-PARITY T0.4)

- **Symptom**: a generated-projection gate that asks `git check-ignore -q <path>` reports "not ignored" the moment a tracked file exists under that path — so the failure mode it was built for (a projection both tracked and ignored, where a later `git rm --cached` silently drops it) reads GREEN. Caught only because the planted-red proof was run: forcing one file into an ignored directory left the gate at rc=0.
- **Root cause**: `check-ignore` answers "would this path be ignored *as a candidate*"; tracked content is never a candidate, and the query is index-aware. Upstream's gate looked correct on paper and passes if you only ever run it on clean trees.
- **Solution**: query the ignore *rule* instead of the index: `git check-ignore --no-index -q <path>` (matches the pattern regardless of tracking), then compare with the tracked set (`git ls-files <path>` being non-empty). Fail on both directions: ignored+tracked, and neither-tracked-nor-ignored. Guard an empty derived path set with exit 2.
- **Verification**: planted red A `git add -f .qoder/rules/common-security/RULE.mdc` → rc=1 naming the file; planted red B `git rm --cached CONSTRAINTS.md` → rc=1 naming the path; restore → rc=0 with per-path state printed.
- **Forbidden**: shipping a tracked-XOR-ignored (or any "is this path ignored") gate without a forced-add negative proof; using plain `check-ignore` where tracked files may exist under the path.

## PIT-11: A PATH-dependent MCP launcher passes every local probe and dies in the host (2026-12-14, GOV-PARITY T6.1)

- **Symptom**: the serena seat probed `fail` with "no initialize response within 60s" while `pixi run -e serena serena --version` answered instantly. The launcher was `exec serena …`, i.e. it relied on `serena` being on PATH.
- **Root cause**: a pixi environment only puts its `bin/` on PATH for processes *it* starts. An MCP host spawns the launcher with the GUI-inherited PATH, where `.pixi/envs/<env>/bin` is absent — so `exec serena` fails inside the child that nobody is watching. Locally it works whenever the shell happens to have the env activated, which is exactly why it survives review.
- **Solution**: address the binary by absolute path in the launcher (`$ROOT/.pixi/envs/<env>/bin/<tool>`), and exit 2 with the install remedy when it is missing, so the caller can classify `environment-blocked` instead of `fail`.
- **Verification**: probe passes with a real `tools/call` (`initial_instructions`); the same launcher fails only when the env is genuinely uninstalled (exit 2, printed as blocked).
- **Forbidden**: shipping an MCP launcher that resolves its binary through PATH, or accepting "it works when I run it by hand" as evidence that it works under the host.

## PIT-12: A path predicate that reaches into a submodule reds every fresh clone (2026-12-14, GOV-PARITY T10.2)

- **Symptom**: the clean-clone acceptance leg failed on a defect-free tree: `[path] .agents/shell/entry.md:10 -> PolyOrch/scripts/gate.sh`. The dev tree passed because the submodule happened to be checked out.
- **Root cause**: `git clone` without `--recursive` leaves the submodule directory empty. A gate that verifies "cited in-repo paths exist" therefore depends on a *setup step*, not on the repo's own contents — the tree is correct and the gate is wrong.
- **Solution**: submodule paths (`PolyOrch/**`) are a declared relation, exempt from the path predicate. If a workflow needs them verified, that is `git submodule update --init` + a separate check, not this gate.
- **Verification**: fresh clone (`git clone --no-hardlinks .`) + `pixi run agent-sync` + `pixi run ci` green after the exemption; the dev tree stays green.
- **Forbidden**: shipping a path/link predicate without running it once on a fresh clone. A dev tree with submodules and local artifacts checked out hides exactly this class.

## PIT-13: A lockfile left unstaged passes every dev-tree gate and reds the fresh clone (2026-12-14, GOV-PARITY T10.2)

- **Symptom**: `gate-cargo-deny` was green in the working tree and failed in a clean clone with the four advisories the P9 batch had supposedly cleared — the clone resolved the old `serde_json` 1.0.154 and `rustls-webpki` 0.103.15.
- **Root cause**: the two `cargo update` bumps had been run but `Cargo.lock` was never staged. Every gate reads the working tree, so the dev tree carried the fixed lock while the repo carried the vulnerable one. The batch's "advisories cleared" claim was true of the machine and false of the repo.
- **Solution**: commit the lockfile with the manifest change (the first rule in `constraints.md`, restated); `commit-lint` now lists `Cargo.lock`, `pixi.lock`, `deny.toml` and `clippy.toml` as durable paths so a lock-only change cannot slip in unexplained.
- **Verification**: `git status` clean after the batch; fresh clone + `pixi run ci` green; the supply-chain gate reads the clone's lock, not the author's.
- **Forbidden**: claiming a dependency fix from a working tree; running a "verification" that never leaves the directory where the fix was made.

## PIT-14: A shared registry field read by three tools with three vocabularies — and an entry point nobody registered (2026-12-14, user-reported `./omnilet.sh mcp setup`)

- **Symptom**: `./omnilet.sh mcp setup` answered `mcp: command not found` and dumped the task list. Behind that one line were two independent defects: (a) no `mcp` task existed although `scripts/mcp-cli.py` prints `run via: pixi run mcp <subcommand>` in five places and carries `index`/`sync` subcommands that no task could reach; (b) `./omnilet.sh agents sync` silently ran `status`, because the task cmd hardcoded the subcommand — a sync request came back `clean`.
- **Root cause**: the CLI-to-task wiring was written per task with the subcommand frozen into the cmd string instead of letting pixi forward the trailing words; and `kind` in `scripts/mcp-servers.json` had three spellings (`npm`, `pixi`, `pypi`) read by three tools with different vocabularies: `mcp-cli.py` and `gate-mcp.py` key off `== "pixi"`, `mcp-probe.py` had a `== "pypi"` branch. The serena entry said `pypi`, so `mcp setup` npm-installed a pypi package (its postinstall died in dash with `Bad substitution`) while `gate-mcp` stayed green through the probe's pypi branch. The one path nobody ran was the broken one.
- **Solution**: the task names the script only — pixi 0.77.1 appends trailing words to the task cmd (verified: `pixi run memory-rotate --help` executed `memory-rotate.py --help`); bare `agents` means `status`, an unknown subcommand exits 2 instead of printing help and claiming success; `kind` now means distribution only (`npm` / `pixi`) and `launcher` means how it starts, so the pixi env check and the launch wrapper are separate fields; the `pypi` branch is deleted.
- **Verification**: `./omnilet.sh mcp setup` → all three servers ready; `mcp status` / `mcp -h` / bare `agents` / `agents sync` (actually syncs) / `agents snyc` → rc 2; `test_registry_kinds_are_one_of_two` planted-red proven (`'pypi' not found in ('npm','pixi') : local-serena`); `ci-all` 16/16.
- **Forbidden**: writing a task cmd that ends in a fixed subcommand when the script is a subcommand CLI; adding a value to a shared registry field without grepping every reader of that field.

## PIT-15: Generator backups swept into commits — twice, because the ignore rule was narrower than the generator (2026-12-14, session review)

- **Symptom**: `git add -A .opencode` staged `.opencode/opencode.json.bak-20261214T153324967302` and then a second one in the next batch. Nothing complained: `ci`, `ci-all` and the commit gate were all green with a backup in the tree. The first one had already shipped in an earlier commit (P6) and stayed unnoticed for weeks.
- **Root cause**: `agent_common.prune_backups` writes `<name>.bak-<stamp>` wherever it rewrites a projection — the hub files at the repo root, `.qoder/rules/`, `.opencode/agents/`. The ignore rule added after the first occurrence covered only `.opencode/`, i.e. one of those directories, so the rule answered "ignored" for the place it was found and "not ignored" for everywhere the same generator also writes. A path-shaped ignore rule written from a single sighting.
- **Solution**: `*.bak-*` (global) instead of `.opencode/*.bak-*`, and `gate-generated` now fails on any tracked path containing `.bak-`, so the invariant is checked and not assumed.
- **Verification**: `git ls-files | grep '\.bak-'` is empty; planted red (`git add -f .opencode/probe.bak-2`) → `GATE-GENERATED ✗ 1 tracked backup(s)` rc=1, removing it → rc=0; `ci-all` 16/16.
- **Forbidden**: writing an ignore rule scoped to the directory where a stray was first seen, when the producer writes to several directories; trusting "it's gitignored" without checking the same generator's other output paths.

## PIT-16: A decision's "Impact" line reads like work that happened; nothing ever checked (2026-12-14, full doc audit)

- **Symptom**: `architecture.md` §⑦ taught the architecture D12-add2/D16/D18 had killed — `Chrome --app=` as the last resort, "**no bundled CEF**", Flatpak as the Linux standard-mode form, wry-on-Linux — for two months after the rulings, while the platform matrix 20 lines below stated the correct endgame. `tech-whitepaper` carried the same dead positions in §4.1/§7.1/§7.2/§8, annotated only at §8. Nothing was red: every gate read the docs it was pointed at, and no gate asked whether a decision had landed.
- **Root cause**: D8 wrote "architecture §⑥ trust-chain extends: …" and D12-add2 wrote "§7.1 errata queued" in their **Impact** sections. Those sentences read as completed work and are cited as such by later sessions, but an Impact line is a *claim*, not a work item: it has no owner, no trigger and no check. The same class produced three other findings in the same audit — a §⑥ that never grew, a `dsl-spec` §9 waiting on a ruling that had already landed, and a plan that still called T7 "expected-blocked".
- **Solution**: a decision that says something will be extended/annotated/queued must land that edit in the SAME batch, or register it as a named open item with a trigger. Reading an Impact line during an audit means checking the named surface, never assuming it.
- **Verification**: `grep -n "errata queued\|extends:\|pending registration\|queued for" .agents/memorys/decisions*.md` — each hit must point at a surface that already carries the change, or at a registered item. The 2026-12-14 run found three hits: two were live obligations with nothing behind them (D8's §⑥ promise and D12-add2's §7.1 errata) and are now landed; the third is an archived historical note about the D6 errata batch, which did happen.
- **Forbidden**: writing a future-tense obligation inside a decision's Impact and treating the entry as its own completion record.

## PIT-17: Evidence parked in a gitignored directory is not evidence — it vanished mid-review (2026-12-14, docs-tree reorg, v2 panel re-review)

- **Symptom**: `.superpowers/sdd/2026-10-26-slice2-web-container/` held 8 markdown files (`progress.md`, 4 task briefs, 3 task reports, ~454 lines) plus 3 commit-range diffs. `status.md` item 6 cited `progress.md` as the substrate for the "Playwright tier never ran green" statement, and a fresh plan (v2) promised to *move* those 8 files into `docs/plans/slice2-web-container/` rather than distil them. Between writing v2 and its re-review the 8 markdown files disappeared (directory mtime 2026-12-14 17:05); only the 3 regenerable diffs remain. The re-review found the plan's central rescue step had no subject: 8 of its 37 operations, and one of its disposition rows, referred to files that no longer existed. `git` cannot help — nothing there was ever tracked.
- **Root cause**: evidence lived in a tool directory whose own `.gitignore` is `*`. Untracked means (a) unrecoverable once deleted, (b) invisible to every gate (`git ls-files` is the corpus for `language-gate`/`gate-prose`), and (c) safe to delete by any session that decides the directory is scratch. The load-bearing sentence pointed *at* the file instead of living in a tracked document, so the claim outlived its substrate without anyone noticing.
- **Solution**: (1) the substrate of a cited claim must be tracked before it is cited — the sentence belongs in a tracked document (`status.md` item 6 already carries the full fact: 550s hang, zero browser children, empty log, libs resolve), with the raw log as an optional extra; (2) any plan step that moves or cites existing files asserts existence in its own acceptance (`test -f` per source path), so a vanished source reds the check instead of quietly shrinking the work; (3) tool directories hold no project content (C45/W2', the same rule that produced D25's neutrality constraint).
- **Verification**: `find .superpowers -name '*.md' | wc -l` = 0 today, `find .superpowers -type f` = 3 `.diff` + `.gitignore`; `grep -rn 'superpowers/sdd' .agents docs AGENTS.md` must resolve only to history/ledger mentions, never as a live pointer; every plan in `docs/plans/` that claims to move files must carry a per-file existence assertion.
- **Forbidden**: citing a gitignored path as the substrate of a statement; writing a plan step that moves files without an existence assertion; treating "it is still on disk" as durability.

### PIT-17 correction note (2026-12-14, appended — the body above is unchanged)

- **The evidence was recovered, byte-exact.** All 8 markdown files are back at
  `.superpowers/sdd/2026-10-26-slice2-web-container/`: `progress.md` (3931 B), 4 task briefs
  (4201 / 5060 / 6760 / 5994 B), 3 task reports (3673 / 5656 / 7936 B). Total **454 lines**,
  which matches the figure the reorg plan itself recorded. The three `.diff` files were never moved.
- **How they were lost — not by the gitignore**: a concurrent execution moved them into
  `docs/plans/slice2-web-container/` and staged them, then rolled the program back. `git checkout --`
  restores TRACKED paths only; the `rm -rf` of the newly created directory deleted the moved
  untracked files with it. The gitignore made them invisible to `git status`, so the rollback
  looked clean while it was destroying content.
- **How they came back**: they had been `git add`-ed before the rollback, so their bytes existed as
  git objects. `git fsck --lost-found` listed the dangling blobs; each was matched by its first-line
  heading and written back under its original name. Nothing was retyped or reconstructed.
- **Correction to a live premise**: any plan step dropped because "the evidence vanished" rests on a
  premise that no longer holds — the files exist and can be moved as originally planned.
- **The lesson, sharpened**: a rollback that mixes tracked and untracked moves must restore the
  untracked side explicitly, and must never `rm -rf` a directory that received untracked content.
  Staging first is what made recovery possible here — by luck, not by design.

## PIT-18: An environmental excuse froze a test tier for a month; a 20-minute bisect found three causes (2026-12-14)

- **Symptom**: the Playwright browser tier was committed UNVERIFIED on 2026-11-11 with the cause
  recorded as "`/tmp` turned read-only". It stayed unrun for a month, and the recorded cause was
  cited as the reason not to retry.
- **Root cause**: the attribution was never tested. A bounded bisect (nine runs, each with a timeout)
  found three stacked causes, none of them `/tmp`: (1) Playwright 1.52's ESM loader path deadlocks
  under a `type: module` package — proven by adding that one field to a scratch dir that otherwise
  passed; (2) the cached Chromium was a **1.3 MB stub** and the headless shell was absent; (3) the
  spec used `import.meta.url` and an in-process `await import()` of an ESM module, both of which
  route back into the deadlocking loader.
- **Solution**: bisect by layer before blaming the environment — runner vs loader vs package type
  vs browser install vs the spec itself. A minimal probe in a scratch directory separates "the tool
  is broken here" from "this project's shape breaks it"; then add one variable at a time.
- **Verification**: `playwright test` 6/6 in 3.6 s and vitest 235/235 in the same tree; logs tracked
  under `docs/plans/slice2-web-container/evidence/`. The bisect table is in `browser-tier-blocker.md`.
- **Forbidden**: recording an untested environmental cause as the reason a check stays unrun. If the
  cause is a guess, label it a guess and name the probe that would confirm it.

## PIT-19: A plugin removed as "noise" was also supplying skills and a config path (2026-12-15)

- **Symptom**: OpenCode logged `failed to load plugin target=oh-my-openagent@4.19.4` on every start.
  The remedy looked obvious — delete the line from `.opencode/opencode.json`. It worked (the log went
  quiet), and only afterwards did the question surface: *what else did that plugin do?* A second
  plugin, `superpowers`, had already been removed the same way, and its 14 skills had silently been
  declared unavailable to the harness.
- **Root cause**: the removal was judged by one signal — the error message — without an inventory of
  what the plugin contributes. A plugin is not only its own failing module: it registers skills,
  injects agents/commands, and its name can appear in the repo's own docs as the *address* of a
  config file. Removing it therefore leaves (a) skills that no longer exist and (b) doc pointers to
  files or skill ids that were never in the repo (`.opencode/agent-model-tiers.md` cited
  `oh-my-openagent.jsonc`, which lives at `.omo/omo.jsonc`; `skill-router` and `think-before-act`
  recommended `/systematic-debugging`, `/brainstorming`, `/verification-before-completion`).
- **Solution**: before removing a plugin, list what it supplies — its `skills/` directory, its
  entrypoint exports, and `grep` its package name across tracked docs. Then remove, and sweep every
  reference in the same commit: replace a removed skill id with the repo's own nearest equivalent
  (`/debugging-and-error-recovery` for `/systematic-debugging`, `/openspec-explore` for
  `/brainstorming`) or delete the pointer, and repoint a phantom config path at the file that
  actually exists.
- **Verification**: `grep -rn "<one of the removed skill ids>" .agents/skills .agents/rules SKILL.md
  AGENTS.md CONSTRAINTS.md` returns nothing; every `/skill` name in `skill-router` resolves to a
  directory under `.agents/skills/`; `grep -rn "oh-my-openagent.jsonc"` outside archives returns
  nothing; `pixi run ci-all` = 16/16, resident 17 305 / 18 000.
- **Forbidden**: treating a load-time error as sufficient evidence that a plugin is disposable, and
  declaring a config edit "done" before sweeping the docs that name the removed component.

## PIT-20: A shared installer whose only repair path is the same fail-closed check cannot recover (2026-12-16, D35 card 1)

- **Symptom**: `mcp-serve.mjs` reported pin drift or a missing binary and told the user to run `pixi run mcp setup`; `setup` invoked the same shared installer and failed with `PIN_DRIFT` or looped "still not at pin". A partial cache (`package.json` at pin, `.bin` missing) was also treated as installed.
- **Root cause**: the shared installer had one mode: refuse on version mismatch and trust the manifest version; it checked neither binary presence nor an explicit repair path. Setup and launch shared that single fail-closed path, so the hinted remedy could not repair the state it described.
- **Solution**: add an explicit opt-in repair mode to `scripts/mcp-install.mjs` (remove the isolated prefix and reinstall the exact pin), have `mcp-cli.py setup` pass `--repair`, have host launch keep failing closed on drift/missing binary with a hint, and validate both package version and `.bin/<bin>` after install.
- **Verification**: `scripts/test_mcp_gate.py::InstallerRepairTest` covers drift repair, missing-binary repair, and fail-closed host behavior; `pixi run mcp setup` reports all servers ready; `pixi run gate-mcp` and `pixi run gate-mcp-probe` pass.
- **Forbidden**: correcting a self-healing path with a new check that fails on the same state; or treating a matching manifest version as proof that the executable exists.

## PIT-21: Appending to an active ledger without measuring char headroom crosses the rotation limit (2026-12-16, D35 write-back)

- **Symptom**: adding a D35 addendum pushed active `decisions.md` from 59,590 to 60,144 chars; `pixi run gate-memory-ledger` failed with "+144 over 60,000" after the entry was already written.
- **Root cause**: the active ledger was close to its 60,000-char threshold (410 chars headroom) and the edit was made without checking remaining capacity; the rotation tool had not been run before appending.
- **Solution**: check remaining ledger headroom before editing (for example `pixi run gate-memory-ledger` or a char count), keep ledger addenda within the remaining chars, or rotate with `python3 scripts/memory-rotate.py --ledger=decisions` first; never raise the limit.
- **Verification**: `pixi run gate-memory-ledger` reports active decisions <= 60,000 (after trim: 59,968 chars); `pixi run gate-numbering` and `pixi run gate-memory-index` stay green.
- **Forbidden**: appending a large addendum or decision without checking the limit, or editing history or raising the cap to hide an overshoot.

## PIT-22: A raw HTML line marker in YAML frontmatter breaks quoted descriptions and naive parsers keep it as text (2026-12-16, language marker migration)

- **Symptom**: appending `<!-- c1:allow:trigger -->` directly to a quoted YAML `description:` line made four skills disappear from the host skill list; after moving it to a YAML comment, repo `skill-lint` still returned the marker inside `description`, inflating length/value checks.
- **Root cause**: the marker was appended after the closing quote instead of forming a YAML comment, and `parse_frontmatter` splits on `key: value` without stripping inline comments outside quotes.
- **Solution**: put the marker on the CJK line as a YAML comment (`# <!-- c1:allow:trigger -->` or `# <!-- c1:allow:vocab -->`) and make `skill-lint.strip_yaml_comment` strip whitespace-preceded `#` comments outside single/double quotes while keeping quoted `#` and word-internal `#` (for example `C#`).
- **Verification**: `scripts/test_skills_surface.py` asserts quoted/mid-word `#` preservation and that the real skill description contains no `c1:allow`; `pixi run gate-skills`, `pixi run language-gate`, and `pixi run gate-agent-lint` pass.
- **Forbidden**: appending raw HTML markers after YAML scalars without a comment prefix, or declaring a frontmatter parser correct while it treats inline comments as data.

## PIT-23: Updating a yanked transitive crate to the next patch can break a pinned downstream dependency (2026-12-16, Task 16 lockfile cleanup)

- **Symptom**: after clearing yanked `serde_derive` and `pin-project-lite`, updating yanked `owned_ttf_parser` from 0.25.1 to 0.25.3 made `pixi run test` fail compiling `ab_glyph 0.2.32` (private field `face` access in `ttfp.rs`).
- **Root cause**: `ab_glyph 0.2.32` was compiled against `owned_ttf_parser 0.25.1`'s public shape; patch release 0.25.3 changed field visibility, a semver-compatible lock update that breaks the pinned consumer. The yanked warning from `gate-cargo-deny` was non-blocking (exit 0).
- **Solution**: keep `owned_ttf_parser 0.25.1` locked (the yanked warning is documented) and move only when a compatible `ab_glyph` upgrade exists; verify the build after any lockfile update, not just `gate-cargo-deny`.
- **Verification**: `pixi run test` passes with 0.25.1 (cargo suite green; compiler 235/235); `pixi run gate-cargo-deny` returns 0 with the remaining yanked warning recorded in plan/status.
- **Forbidden**: treating `cargo update` or a clean deny check as proof of a buildable lockfile without running the workspace tests.

## PIT-24: CEF native window mode must drop headless/windowless settings; OSR resize needs was_resized() (2026-12-17, Phase 1 spike)

- **Symptom**: reusing the OSR boot profile under `--window` either fails with "Missing X server or $DISPLAY" during headless switches or silently stays windowless; OSR `resize()` left page innerWidth at the old size (800x600 after requesting 1024x768).
- **Root cause**: `CefBackend::boot` hardcoded `windowless_rendering_enabled=true` and `EngineApp` always appended `headless=new`, `ozone-platform=headless`, `disable-gpu-compositing`; OSR resize invalidated but never called `host.was_resized()`. Also creating an X window before `boot()` duplicates windows in CEF child processes (CEF-01).
- **Solution**: select mode via `BootOptions` before boot, set `windowless_rendering_enabled=false`, omit the three headless switches for windowed mode, use `WindowInfo { parent_window: 0, runtime_style: ALLOY }`, add `disable-lcd-text` for cross-X-server screenshot equality, call `host.was_resized()` in OSR resize, and always boot before creating host windows.
- **Verification**: `docs/plans/mvp-roadmap/evidence/phase1/window-spike.md`, `task-1.1.log`, `e2e/report.json` (windowed open/click/close rc=0; :0 and :99 baselines changed_pixels=0).
- **Forbidden**: appending headless/ozone switches unconditionally, assuming OSR invalidate resizes the viewport, or creating windows before CEF-01 boot.

## PIT-25: WebResourceResponse stream closed by try-with-resources yields net::ERR_FAILED (2026-12-18, Phase 4 Task 4.5)

- **Symptom**: Android WebView logs page started/finished but CDP shows `chrome-error://chromewebdata/` and `onReceivedError` reports `net::ERR_FAILED` for `https://appassets.androidplatform.net/index.html`.
- **Root cause**: `servePackage` returned a `WebResourceResponse` backed by a `FileInputStream` inside try-with-resources; returning closed the stream before WebView read it.
- **Solution**: read the file bytes into a `ByteArrayInputStream` inside the try block, close the file stream, and hand the in-memory stream to WebResourceResponse; recursive package asset extraction also precedes serving.
- **Verification**: `pixi run test-e2e-mobile --platform android` -> status passed, probe=0/probe=1 texts, screenshots and logcat under `docs/plans/mvp-roadmap/evidence/phase4/e2e/android/`.
- **Forbidden**: returning a WebResourceResponse whose InputStream is closed at return time; assuming a "page finished" logcat line proves the page loaded (assert DOM via CDP).

## PIT-26: A new workspace member with a conflicting feature graph breaks `cargo test --workspace` (2026-12-18, Phase 5 Task 5.3)

- **Symptom**: `pixi run test-unit` failed rc=101 with `features v8 and lite are mutually exclusive; enable exactly one engine` in `omnilet-abi`, although `cargo test -p omnilet-perf-probe` had passed.
- **Root cause**: Task 5.1 added `omnilet-perf-probe` with an unconditional `omnilet-abi` dependency enabling `lite`; in the same workspace build graph `omnilet-abi` itself (and default-feature members) enabled `v8`, so Cargo unified both mutually exclusive features.
- **Solution**: make the lite dependency optional in `omnilet-perf-probe` (`default = []`, `lite = ["dep:omnilet-abi"]`), keep a no-feature stub main, and build the measurement probe with `--features lite`; update `scripts/perf_harness.py` and the harness regression test.
- **Verification**: `pixi run cargo check --workspace`, `pixi run cargo clippy --workspace --all-targets -- -D warnings`, `pixi run cargo test -p omnilet-perf-probe --features lite`, and `pixi run test-unit` all rc=0.
- **Forbidden**: treating a single-package test as proof of the workspace feature graph, or removing the mutual-exclusion guard from `omnilet-abi`.

## PIT-27: Testlab suites write into tracked evidence paths, so `release-gate` dirties the worktree (2026-12-18, Phase 5 Task 5.3)

- **Symptom**: running `pixi run release-gate` modified tracked files under `docs/plans/mvp-roadmap/evidence/phase1/e2e/` and `docs/plans/mvp-roadmap/evidence/phase4/e2e/android/` (reports, logs, screenshots).
- **Root cause**: the existing testlab container and mobile suites write fresh output to their historical tracked evidence locations by design; `release-gate` composes those suites.
- **Solution**: after a local release-gate run, check `git status --short` and restore incidental evidence refreshes not meant for the commit (`git checkout HEAD -- <paths>`); keep the release-gate report in the current task evidence.
- **Verification**: `git status --short` after restoring the phase1/phase4 evidence paths lists only the intended Task 5.3 files.
- **Forbidden**: committing unrelated refreshed testlab evidence without review, or assuming gate commands leave the worktree untouched.

## PIT-28: Python os.wait4 child ru_maxrss inherits the parent RSS high-water mark (2026-12-18, Phase 5 G1 follow-up)

- **Symptom**: G1 lite `memoryPeakMb` reported a constant ~21.875MB while `/proc/self` VmHWM and GNU time showed the probe at ~4.5MB; allocating 48MB in the Python harness made `/bin/true` report 59.168MB.
- **Root cause**: on fork/exec, Python `subprocess.Popen` + `os.wait4` child `ru_maxrss` includes the parent interpreter's pre-exec RSS high-water mark, so the harness measured itself instead of the probe.
- **Solution**: wrap the probe with GNU `/usr/bin/time -f %M -o <file>` (a tiny time parent reports the probe child's wait4 peak RSS), parse that value, and keep a regression test that allocates 48MB in the Python parent and asserts the fake probe reports <15MB.
- **Verification**: `python3 -m unittest scripts.test_perf_harness` (8 tests OK); `pixi run measure-perf -- --profile lite --out docs/plans/mvp-roadmap/evidence/phase5/perf/g1-lite.json` rc=0 with memoryPeakMb 4.488MB.
- **Forbidden**: trusting Python `os.wait4`/`resource` child RSS in a memory-budget harness without a parent-inflation control test.

## PIT-29: V8 158.1.0 Android source build fails on excluded crate inputs and Cargo job override (2026-12-18, Android standard V8 unblock)

- **Symptom**: `V8_FROM_SOURCE=1` for `x86_64-linux-android` failed on GN undefined `android_ndk_version`, missing `build/android` pydeps, missing `android_toolchain/ndk`, missing `icudtl.dat`, missing `v8/tools/metagen` and tools files, missing `third_party/rust` vendor, and missing `libclang_rt.builtins-x86_64-android.a`; 12-way ninja was OOM-killed (`pipeline.o` code 137); bindgen then failed finding libc++ `<stddef.h>` because `BINDGEN_EXTRA_CLANG_ARGS` used `-I` before libc++.
- **Root cause**: the published v8 crate trims Android-only GN/ICU/tools/Rust-vendor inputs; build.rs downloads to `third_party/android_ndk` while V8 158 build config points at `third_party/android_toolchain/ndk`; Cargo overrides `NUM_JOBS` for build scripts with its own job count; the lite bindgen env var leaked into standard V8 bindgen.
- **Solution**: apply and document the local workarounds in `docs/plans/mvp-roadmap/evidence/phase5/android-v8/source-build.md`; set `CARGO_BUILD_JOBS=6` (not only `NUM_JOBS`); in `scripts/build_android_jni.sh` pass standard bindgen NDK resource headers with `-isystem` after V8 libc++ includes.
- **Verification**: `./scripts/build_android_jni.sh --flavor standard` rc=0; `mobile-android-standard` AVD E2E 21/21 with engine `v8` (`docs/plans/mvp-roadmap/evidence/phase5/android-v8/standard/report.json`).
- **Forbidden**: relying on `NUM_JOBS` alone when invoking Cargo/make wrappers, or placing NDK clang resource headers ahead of V8 libc++ include paths.

## PIT-30: skia-safe prebuilt archive pins glibc 2.32 symbol and crate tarball lacks Skia submodules (2026-12-24, Track H D1 Task 0)

- **Symptom**: `skia-safe 0.159.0` prebuilt Linux archive links then fails with `undefined symbol: __libc_single_threaded` from `SkSLProgram.o` on Ubuntu 20.04 (glibc 2.31); forcing a source build fails in ninja with missing `skia/third_party/externals/libpng/png.c`, and the build script logs `IS NOT TOP-LEVEL GIT DIRECTORY` for every external.
- **Root cause**: the prebuilt asset was built against glibc >= 2.32, which introduced `__libc_single_threaded`; the crates.io `skia-bindings` tarball downloads Skia from GitHub codeload without submodule contents, so a fallback source build cannot find pinned externals (and this host has no clang).
- **Solution**: use the default `skia-safe` features so the existing prebuilt asset (`jpegd-jpege-pdf`) is selected (feature-minimal sets have no asset), and provide a Linux-gnu-only compatibility static `__libc_single_threaded: u8 = 0` in `crates/omnilet-hmi-render/src/lib.rs` (zero selects the multi-thread-safe path); keep the pin exact and document the host note in `docs/modules/hmi-renderer.md`.
- **Verification**: `pixi run cargo test -p omnilet-hmi-render` 16 passed (golden PNG byte-equal, sha256 `c65c5d523263e538afe048a9876406a3c4169120cc05091c174d49a57c6b650b`); `pixi run cargo clippy --workspace --all-targets -- -D warnings` exit 0; `pixi run gate-cargo-deny` ok.
- **Forbidden**: adding `default-features = false` with only `binary-cache` (no matching asset), or retrying the codeload source build expecting submodules; before upgrading `skia-safe` or moving to a newer-glibc host, re-check whether the compatibility static conflicts with libc's own symbol and remove it under a recorded decision.
