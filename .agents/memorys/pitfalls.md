# OmniLet Pitfalls

> Append-only. New entries take the next number (PIT-{n}), five-part form (Symptom / Root cause / Solution / Verification).
> This store starts empty: the predecessor's 30+ pitfalls (wgpu/naga/rendering-specific) are archived at `.refinfo/VisiaEngine/.agents/memorys/pitfalls.md`. Project-agnostic tooling lessons survive as rules in `.agents/rules/common/edit-safety.md` — check there (and grep the archive) before re-learning an old lesson.

## Format example

## PIT-{n}: Title (date)

- **Symptom**: [what was observed]
- **Root cause**: [why it happened]
- **Solution**: [the correct approach]
- **Verification**: [check command / how to prove it fixed]
- **Forbidden**: [the anti-pattern to never repeat]

<!-- Real entries append below. -->

> Entries PIT-1..PIT-2 were moved to [pitfalls-archived.md](pitfalls-archived.md) on 2026-12-18 (threshold 40000 chars). Ids are unchanged and citations still resolve.

> Entries PIT-3..PIT-4 were moved to [pitfalls-archived.md](pitfalls-archived.md) on 2026-12-18 (threshold 40000 chars). Ids are unchanged and citations still resolve.

> Entries PIT-5..PIT-5 were moved to [pitfalls-archived.md](pitfalls-archived.md) on 2026-12-18 (threshold 40000 chars). Ids are unchanged and citations still resolve.

> Entries PIT-6..PIT-12 were moved to [pitfalls-archived.md](pitfalls-archived.md) on 2026-12-24 (housekeeping rotation; configured limit 40000 chars). Ids are unchanged and citations still resolve.

> Entries PIT-13..PIT-13 were moved to [pitfalls-archived.md](pitfalls-archived.md) on 2026-12-28 (threshold 40000 chars). Ids are unchanged and citations still resolve.

> Entries PIT-14..PIT-14 were moved to [pitfalls-archived.md](pitfalls-archived.md) on 2026-12-28 (threshold 40000 chars). Ids are unchanged and citations still resolve.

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
## PIT-31: GNOME composite overlay returned by XQueryPointer is absent from XQueryTree (2026-12-27, Track H D8 Task 4)
- **Symptom**: on fixed `DISPLAY=:0` (GNOME/mutter), `XQueryPointer(root)` returned child window `0x5e` at the smoke target even when the smoke frame was topmost, and `XQueryTree(root)` did not list `0x5e`, so a strict root-child-vs-window-or-ancestor guard failed every run.
- **Root cause**: the compositor's Composite Overlay Window is an override-redirect full-screen window parented to root but omitted from the XQueryTree child list; XQueryPointer still reports it as the root child at the pointer.
- **Solution**: accept an untracked XQueryPointer child only when `XGetWindowAttributes` proves viewable + override-redirect + size >= root size, then scan `XQueryTree(root)` from topmost to bottommost to verify the topmost normal window under the target is the smoke window or an ancestor; abort on any normal occluder.
- **Verification**: fixed-X11 `window_smoke` exit 0 with eight lines, guard passed three consecutive runs; normal occluder path still aborts with `guard=topmost ...`.
- **Forbidden**: silently skipping an arbitrary untracked/override-redirect child without still checking the topmost normal root-tree window.
## PIT-32: Exiting the XTEST smoke on final key press leaves the synthetic key held (2026-12-27, Track H D8 Task 4)
- **Symptom**: after a successful fixed-X11 run, the next run failed with `timeout waiting for input` and showed repeated `Key { key: Some(Enter), repeat: true }` events; runs alternated pass/fail.
- **Root cause**: the smoke exited immediately when the final Enter press updated state, before the helper's 40 ms delayed release was sent; Return stayed pressed on the shared X server and the next fake press produced repeat-filtered events.
- **Solution**: helper sends `HostSmokeEvent::Completed` only after the final key release + event delay; main waits for `Completed` before printing the eighth line and exiting.
- **Verification**: three consecutive fixed-X11 `window_smoke` runs exit 0 with the exact eight lines and no stray repeat events.
- **Forbidden**: treating key-press-derived state completion as proof the whole XTEST press/release sequence landed on a shared X server.
## PIT-33: Keyboard-only D8 smoke is intercepted when real ibus engine is active (2026-12-27, Track H D9 Task 4)
- **Symptom**: running `window_smoke` through `run_fixed_x11_ime.sh` timed out in the D8 host stage (`host_input timeout waiting for input`) before printing `HOST_INPUT_SMOKE`; the same example passed without `XMODIFIERS=@im=ibus`.
- **Root cause**: `HostStage` applied the adapter's `SetImeAllowed(true)` action when an input focused; with the wrapper's active `libpinyin` engine, winit enabled XIM and the injected `a`,`b`,`c`,`d` keys entered IME preedit instead of the logical editor.
- **Solution**: keep the D8 `HostStage` keyboard smoke deterministic by leaving window IME disabled there (adapter action computation is unchanged); `ImeStage` owns applying `SetImeAllowed`/`SetImeCursorArea` for the real IME proof.
- **Verification**: fixed-X11 wrapper `window_smoke` exit 0 with unchanged eight-line prefix + ninth `IME_SMOKE`; direct run still prints the exact D8 eight lines; `pixi run cargo test -p omnilet-hmi-host` 78 passed.
- **Forbidden**: enabling window IME in a keyboard-only stage while running under an active `XMODIFIERS=@im=ibus` engine.
## PIT-34: XTEST motion to the pointer's current coordinates emits no CursorMoved (2026-12-27, Track H D9 Task 4)
- **Symptom**: the D9 `ImeStage` click produced `PointerTap { x: 0.0, y: 0.0 }`, missed the first input, and timed out waiting for IME preedit.
- **Root cause**: the D8 helper left the real pointer on the same first-input center; `XWarpPointer`/`XTestFakeMotionEvent` to the identical position generated no motion event, so the fresh `WinitInputState` cursor stayed at its initial (0,0).
- **Solution**: in `x11_inject::run_ime_sequence`, move the pointer one pixel off-target, flush/sleep, then move to the target and run the existing pointer/target/focus guards before clicking.
- **Verification**: three consecutive fixed-X11 wrapper `window_smoke` runs exit 0 with nine lines and one `IME_CANDIDATE`; evidence in `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/d9.log`.
- **Forbidden**: assuming an XTEST synthetic motion to the pointer's current location always produces `CursorMoved` before a click.
## PIT-35: ibus engine switch rc is not a success signal and pixi python shadows Pillow (2026-12-27, Track H D9 Task 0/1)
- **Symptom**: `ibus engine libpinyin` exited 1 while the active engine became `libpinyin`; `python3` under `pixi run` lacked Pillow while the caller's system `python3` imported it.
- **Root cause**: this fixed desktop's ibus CLI returns 1 despite a successful engine change, and the pixi environment precedence shadows the Pillow-capable interpreter for child processes.
- **Solution**: the wrapper logs the switch rc, verifies the active engine via `ibus engine` with bounded retries, and exports the caller's Pillow-capable interpreter as `OMNILET_IME_PYTHON` for probe/smoke diff subprocesses; restore still verifies the old engine.
- **Verification**: `docs/plans/_archive/track-h-d9-real-ime-caret/evidence/task0-probe.log` baseline/restart exit 0 with engine restored; wrapper smoke emits one `IME_CANDIDATE` line and restores `xkb:us::eng`.
- **Forbidden**: treating `ibus engine <name>` rc or an unverified `python3` lookup inside the pixi environment as success without checking active engine and `import PIL`.

## PIT-36: rustfmt invoked on lib.rs recursively formats sibling module files (2026-12-27, Track H D11 Task 0)
- **Symptom**: `pixi run rustfmt --edition 2024 <keymap.rs> crates/omnilet-hmi-host/src/lib.rs <test.rs>` left eight unrelated `hmi-host/src/*.rs` files modified with formatting-only diffs.
- **Root cause**: rustfmt follows `mod` declarations from `lib.rs` and reformats discovered child modules even when only lib.rs was named on the command line.
- **Solution**: format individual leaf files only, or pass `--config skip_children=true` when touching a module root; never run workspace-wide `cargo fmt`.
- **Verification**: after formatting a touched file, `git status --short` lists only the intended files; revert unrelated formatting with `git checkout HEAD -- <paths>`.
- **Forbidden**: naming `lib.rs`/`mod.rs` in a multi-file rustfmt invocation without `skip_children=true` and assuming only listed files change.

## PIT-37: CEF session D-Bus probes trigger a GNOME shell pointer grab that blocks XTEST clicks (2026-12-28, HMI gallery Task 6)
- **Symptom**: after switching to Web mode (or after headless CEF `--check`), synthetic XTEST clicks stopped reaching the gallery window and `XGrabPointer` returned AlreadyGrabbed; pressing Escape released the grab. The same failure also hit CEF OSR lifecycle examples on the fixed-X11 desktop.
- **Root cause**: Chromium/CEF connects to the session D-Bus (`DBUS_SESSION_BUS_ADDRESS`) during pump even under Ozone headless; on this GNOME Shell desktop that triggers a mutter guard-window pointer grab that persists after the CEF process exits.
- **Solution**: `scripts/run_gallery.sh` unsets `DBUS_SESSION_BUS_ADDRESS` for the gallery process (offline OSR needs no desktop session bus), and `xtest_smoke.rs` uses the XTEST pointer device (`XTestFakeDeviceButtonEvent` on the `Virtual core XTEST pointer`) plus live `XTranslateCoordinates` client-to-root mapping with focus/topmost/button-release guards.
- **Verification**: `DISPLAY=:0 XAUTHORITY=/run/user/1000/gdm/Xauthority timeout 60 bash scripts/run_fixed_x11_gallery.sh --smoke` three repeats rc=0 with exact `GALLERY_WINDOW_SMOKE ... input=xtest`; `XGrabPointer` probe stays 0 before and after the run.
- **Forbidden**: running CEF OSR on a shared GNOME fixed-X11 desktop without isolating the session bus, or assuming XTEST core button events still reach winit while a mutter grab is active.

## PIT-38: First CEF OSR paint can be a uniform black frame before page content renders (2026-12-28, HMI gallery Web mode)
- **Symptom**: clicking `Web` in the interactive gallery showed a black body under the web top bar; screenshots/check/smoke still passed because they waited for offline assets and later frames, or captured frames after clicks.
- **Root cause**: `WebView::load` accepted the first non-null OSR frame (CEF can emit an initial uniform black/transparent paint before the page paints); interactive redraw displayed that frame and then repainted with content.
- **Solution**: `web_view.rs` rejects uniform black/transparent frames via `frame_has_content` and waits for a content frame plus the gallery's four offline assets before switching visible mode; blank frames never replace the cached content frame.
- **Verification**: unit test `rejects_uniform_black_and_accepts_two_tone_content`; interactive Web click first-frame dump has page content (`#eef2ff` body sample); fixed-X11 `--check` and `--smoke` still exit 0 with exact lines.
- **Forbidden**: treating the first CEF OSR paint callback as proof the page content is rendered, or letting uniform startup frames enter the interactive composer.

## PIT-39: Web/Native visual mismatch from browser defaults and border layout (2026-12-28, gallery parity)
- **Symptom**: gallery Web mode boxes were shifted/scaled vs Native (body equal pixels 63.65%; `box-a` 264x112 vs 240x88; body shifted +8px).
- **Root cause**: browser `body` margin 8px, content-box vs HMI border-box sizing, default button/input styles/text alignment, and `border` consuming content space in CSS border-box while HMI draws it inside width/height.
- **Solution**: web shell reset (margin 0, border-box, overflow hidden, Noto Sans CJK SC font, unstyled left-aligned controls) plus CSS emitter mapping `border` shorthand to inset box-shadow; gate `gate-gallery-parity` compares all 7 sections' native/web boxes and styles in real Chromium (144 nodes).
- **Verification**: `pixi run gate-gallery-parity` -> `GALLERY_PARITY ok sections=7 nodes=144`; planted red without reset fails `layout.rect[0]: native=0 web=8`; Playwright gallery geometry test green; web screenshots body equal 98.61%.
- **Forbidden**: authoring Web/Native parity from a single-target screenshot or assuming browser defaults match the HMI layout contract.

## PIT-40: Structural box parity missed padded text placement (2026-12-28)
- **Symptom**: Native/Web node boxes and colors matched, but HMI button labels sat at the box top-left while Web labels were inset by CSS padding (user screenshots showed "HMI Gallery"/"Layout" misaligned).
- **Root cause**: HMI static/dynamic DrawTextV3 drew on the full node rect ignoring `padding`, while Web text renders inside the padding content box; parity dump did not compare text rects and the 95% pixel threshold tolerated the small shifted-text delta.
- **Solution**: inset HMI DrawTextV3 rects by node padding in `compiler/src/codegen/hmi-layout.ts` and `crates/omnilet-hmi-render/src/dynamic.rs`; make Web controls inherit line-height 1.3; emit and compare `text_rect` (<=1px) in `gate-gallery-parity`.
- **Verification**: planted red -> `text_rect[0]: native=16 web=26`; green -> `GALLERY_PARITY ok sections=7 nodes=144 pixel_min=98.42%`; button text bbox identical `(27,122,70,136)` both targets.
- **Forbidden**: trusting element bounding boxes/styles alone as text-layout parity proof; padded text must be checked at the content-box rect and pixel frame.

## PIT-41: macOS winit+CEF OSR reentrancy/input lag (2026-12-29)
- **Cause/fix**: NSApp pump under winit guard, no schedule hook, per-tick conversion; fixed by async create, CFRunLoopTimer pump, BrowserProcessHandler hook, paint-gen redraw.
- **Verify**: `--smoke` 3x rc=0. **Forbidden**: pump in winit callbacks; per-tick conversion.

## PIT-42: macOS Metal double-sRGB colors (2026-12-29)
- **Cause/fix**: sRGB bytes in `Rgba8Unorm` into `Bgra8UnormSrgb` double-encode (`#1f2937` -> `(100,111,126)`); fixed with non-sRGB target view/pipeline in `render_target_format()`.
- **Verify**: host lib test; live check; acceptance. **Forbidden**: raw sRGB into sRGB target.

## PIT-43: Android skia prebuilt needs NDK r27 libc++; rquickjs iOS bindings absent (2026-12-29)
- **Symptom**: with NDK 25.1.8937393 an Android `.so` linking `omnilet-hmi-render` fails at dlopen with missing `_ZTVNSt6__ndk118basic_stringstream...`; `omnilet-hmi-host --target x86_64-apple-ios` fails on missing `rquickjs-sys/src/bindings/x86_64-apple-ios.rs`.
- **Root cause**: skia-prebuilt 0.159.0 was built with clang 18/NDK r27 libc++ ABI; `rquickjs-sys` ships no iOS bindings by default.
- **Solution**: link HMI Android builds with NDK r27 (`27.2.12479018`) while keeping NDK 25 for default non-hmi builds; for bindgen, prepend NDK clang to `PATH` so bindgen include detection matches the target sysroot (Xcode clang resource headers break sysroot C headers). For iOS, inject `ScriptEngineFactory` (JSC already builds) instead of forcing rquickjs.
- **Verification**: Android JNI lite+hmi build rc=0 and emulator Native frame 8-16ms; default lite no-hmi build rc=0; `omnilet-jsengine-jsc --target x86_64-apple-ios` rc=0.
- **Forbidden**: mixing NDK 25 libc++ with skia-prebuilt libskia.a; assuming rquickjs compiles for iOS without bindgen.

## PIT-44: cfg-gating a public module can break existing examples; switch UI must fail closed (2026-12-29)
- **Symptom**: after gating `omnilet-hmi-host::x11_clipboard` with `not(target_os="macos")`, `cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings` failed on `examples/support/input_followup_stage.rs:15` (unresolved import); Android `switchMode(true)` hid the WebView before checking `nativeHmiCreate`, leaving an empty NativeView when the JNI `hmi` feature or script was missing.
- **Root cause**: public module visibility changed without sweeping examples; UI mode toggle updated visibility before validating session/frame creation.
- **Solution**: gate `x11_clipboard` only with `feature = "desktop"`; in `switchMode` create session, replay section and render first frame before toggling visibility, else stay on Web with an alert.
- **Verification**: `cargo clippy -p omnilet-hmi-host --all-targets -- -D warnings` rc=0; `cargo check -p omnilet-android-jni --target x86_64-linux-android --no-default-features --features lite,hmi` rc=0; Native switch evidence.
- **Forbidden**: hiding a working view before the replacement view has a valid first frame; cfg-gating a public module without compiling `--all-targets`.

## PIT-45: Responsive HMI hidden nodes must stay in the session tree; ImageView must upscale on high-DPI (2026-12-29)
- **Symptom**: hiding the HMI menu via `display: none` pruned its section buttons from the rendered tree, so `nativeHmiTapSection` could not find `selectText` and shell taps stopped changing sections; on a 2x density tablet the Native frame appeared at half size centered inside the content area.
- **Root cause**: generated JS skipped hidden nodes entirely before Rust parsing; Android `ImageView.ScaleType.CENTER_INSIDE` never enlarges a bitmap whose intrinsic pixel size is smaller than the view.
- **Solution**: keep hidden nodes in the dynamic tree (`display: "none"` parsed as `hidden`), skip them in layout/emit only, and let `find_tap_uid` still find their tap methods; use `FIT_CENTER` on Android and `.scaleAspectFit` on iOS with logical CSS-px viewports resized on rotation.
- **Verification**: Android phone/tablet regression passes (Native section tap diff, rotation state, Web return `abc` preserved); iOS `testGalleryNativeSwitchAndStateRetention` passes with portrait/landscape screenshots.
- **Forbidden**: pruning hidden nodes before the session tree; using `CENTER_INSIDE` for scaled-up HMI frames on density > 1.

## PIT-46: Native input needs pointer_tap + hidden IME control; adjustPan/resize pitfalls (2026-12-29)
- **Symptom**: tapping a Native HMI input did nothing; wiring a hidden `EditText` with default window soft-input mode caused the whole shell to pan or resize (tablet viewport collapsed to 960x161).
- **Root cause**: `DynamicSession::tap_at` ignores input nodes; mobile bridges had no input/IME API; hidden input at the screen edge triggers Android adjustPan/adjustResize.
- **Solution**: expose `pointer_tap`/input value/caret/insert/backspace/confirm/blur; use hidden `EditText`/`UITextField` forwarding text, set `android:windowSoftInputMode="adjustNothing"` so keyboard overlays without panning/resizing the HMI frame; dismiss on blur via `DynamicSession::blur_input`.
- **Verification**: Android phone/tablet regression 17/17 (Native keyboard shown, text updates frame, dismissed on blur); iOS `testGalleryNativeInput` passes with `Echo: input=abc` screenshot.
- **Forbidden**: routing input taps through `tap_at`; leaving Android soft input at default pan/resize with a hidden input at the edge.

## PIT-47: iOS Simulator suppresses the software keyboard while Connect Hardware Keyboard is on (2026-12-29)
- **Symptom**: Native input focused and accepted `abc`, but no on-screen keyboard appeared on the iOS Simulator; Android showed it.
- **Root cause**: Simulator per-device preference `ConnectHardwareKeyboard=true` makes iOS suppress the software keyboard; our app only has public `becomeFirstResponder()` (iOS has no force-software-keyboard API). The simulator menu checkmark also stayed on while only the global defaults key was changed.
- **Solution**: quit Simulator, set both global and `DevicePreferences/<UDID>/ConnectHardwareKeyboard` to false in `~/Library/Preferences/com.apple.iphonesimulator.plist` (or toggle I/O > Keyboard > Connect Hardware Keyboard off), restart Simulator/device. Verified by XCUITest screenshot showing the system keyboard.
- **Verification**: `xcrun simctl` screenshot during `testGalleryNativeInput` shows the keyboard; `xcrun simctl spawn ... defaults read com.apple.keyboard.preferences` / plist check; menu mark cleared after device reboot.
- **Forbidden**: assuming iOS app code can force the software keyboard while a hardware keyboard is attached; only Android `InputMethodManager.showSoftInput` can request it explicitly.

## PIT-48: WKWebView package HTML must carry viewport meta before layout (2026-12-29)
- **Symptom**: after skipping injected component CSS for the gallery on iOS, Web mode appeared zoomed/clipped; Android Web was correct.
- **Root cause**: Android injected `<meta name="viewport">` into the served HTML; iOS only injected it via a document-start JS user script, which WKWebView did not apply before first layout, leaving the 980px layout viewport so the `@media (max-width: 899px)` shared rules did not trigger.
- **Solution**: inject viewport meta in `PackageSchemeHandler` HTML responses (and keep the user-script fallback); shared CSS media rules now apply on both platforms.
- **Verification**: `evidence/ios-web-layout.png` shows full mobile layout matching Native; `OmniLetGalleryUITests` Web test passes.
- **Forbidden**: relying on late JS DOM injection for the viewport meta when initial layout is CSS media-query driven.

## PIT-49: iOS WKWebView auto-zooms on focusing an input smaller than 16px (2026-12-29)
- **Symptom**: tapping the Input field in iOS Web mode zoomed the page (controls got larger/clipped) and after dismissing the keyboard the zoom stayed; Native mode did not zoom.
- **Root cause**: WebKit auto-zooms the scroll view when a focused editable has computed `font-size` below 16px. The shared mobile CSS had `.field { font-size: 14px }` (and 12px in the short-height breakpoint). Native input renders its own text and never triggers WebKit focus zoom.
- **Solution**: keep focused editable fields at 16px in the mobile breakpoints (`.field { font-size: 16px }`; short-height height 32px to stay compact). Do not disable zoom with `maximum-scale=1` (hurts accessibility and does not restore zoom).
- **Verification**: `OmniLetGalleryUITests/testGalleryMobileWebInputFocusDoesNotZoom` passes; screenshots `evidence/ios-web-input-focused.png` and `evidence/ios-web-input-restored.png` show unchanged field frames and restored layout after dismiss.
- **Forbidden**: setting input font-size below 16px on mobile Web without an explicit zoom-suppression story.

## PIT-50: Served package HTML without UTF-8 charset renders CJK mojibake on WKWebView (2026-12-29)
- **Symptom**: iOS Web Text section rendered `涓囧簲鐢荤...` instead of `万应画廊`; Native and Android Web were correct.
- **Root cause**: compiled `index.html` had no `<meta charset="utf-8">`, and the iOS `WKURLSchemeHandler` served `Content-Type: text/html` without a charset parameter. Android's `WebResourceResponse` explicitly passed `"utf-8"`, masking the missing HTML declaration.
- **Solution**: emit `<meta charset="utf-8">` in the compiler web shell (`compiler/src/codegen/html.ts`) and append `; charset=utf-8` to text/js/css/json responses in `PackageSchemeHandler`.
- **Verification**: `OmniLetGalleryUITests/testGalleryWebChineseTextRenders` passes; screenshot `evidence/ios-web-text-charset.png` shows `万应画廊` matching Native.
- **Forbidden**: serving compiled web packages without an explicit UTF-8 charset in the HTML head and response headers.

## PIT-51: macOS CEF layout dump misreads stale eval results as action failure (2026-12-29)
- **Symptom**: `gallery_parity.py` failed with `GALLERY_ERROR parity CEF eval timeout` at the `input-focused` state although the page and CEF probe worked.
- **Root cause**: `cef_eval` sends scripts repeatedly for wait/ready/tree evaluations; a delayed response from a previous send could arrive during a single-shot action evaluation. The loop treated any non-matching payload as failure and returned immediately.
- **Solution**: ignore non-matching eval payloads and keep pumping until the matching payload arrives or the deadline expires (`crates/omnilet-gallery/src/layout_dump.rs`).
- **Verification**: `python3 scripts/gallery_parity.py` passes with both `wkwebview` and `cef` engines over 7 sections and 10 states (`GALLERY_PARITY ok`).
- **Forbidden**: treating a single unmatched `cefQuery` payload as a fatal single-shot eval failure while earlier async evals may still respond.

## PIT-52: Android aapt silently omits asset directories starting with underscore (2026-12-30)
- **Symptom**: the shared web font route worked on macOS/iOS but Android Web got `FileNotFoundException: __omnilet-fonts/NotoSansCJKsc-Regular.otf`; the generated asset file existed in `build/generated`, yet `unzip -l app.apk` showed no `.otf`.
- **Root cause**: aapt/AGP asset packaging ignores filenames/directories beginning with `_` (hidden/resource-name rules), so `__omnilet-fonts/` never entered the APK.
- **Solution**: use `omnilet-fonts/` (no leading underscore) in the compiler `@font-face` URL, runtime virtual routes, iOS resource folder, and Android staged assets.
- **Verification**: `unzip -l app-lite-debug.apk | grep .otf` shows `assets/omnilet-fonts/NotoSansCJKsc-Regular.otf`; in WebView `document.fonts.check('16px "OmniLet Sans"') === true` and face status `loaded`.
- **Forbidden**: naming bundled asset directories with a leading `_` or `.` on Android.

## PIT-53: WebKit touch-action: manipulation does not reliably stop WKWebView double-tap zoom (2026-12-30)
- **Symptom**: after D61 added `touch-action: manipulation` to html/body/buttons/inputs in shared CSS, manual iOS WKWebView double-tapping Add item still zoomed/clipped the page.
- **Root cause**: touch-action support in WebKit/WKWebView does not reliably suppress the WKWebView double-tap zoom gesture (WebKit bug 149854 discussion reports parser support without double-tap effect), and the D61 test used XCUITest `doubleTap()` which did not reproduce the native gesture.
- **Solution**: lock zoom at the iOS shell boundary: viewport meta `maximum-scale=1, user-scalable=no` (replacing existing meta), explicit `ignoresViewportScaleLimits = false`, disable `scrollView.pinchGestureRecognizer`, clamp min/max zoom scale to 1 and disable internal double-tap UITapGestureRecognizers on load/finish; keep touch-action for fast tap.
- **Verification**: pinch test `testGalleryWebZoomGesturesDoNotZoom` failed before fix (button frame 0 vs 16 after pinch) and passes after; `PackageSchemeHandlerTests.testViewportMetaDisablesZoomAndReplacesExisting`; full acceptance `pixi run test-ios-gallery-zoom`.
- **Forbidden**: relying on CSS touch-action alone to stop WKWebView double-tap zoom; relying only on XCUITest `doubleTap()` as zoom proof (pinch test is the red-capable gesture proof).

## PIT-54: Whole-region innerHTML replace breaks input focus switch across blur-driven microtask (2026-12-30)
- **Symptom**: iOS/Android Web tapping first input opened keyboard; tapping second input lost focus and dismissed keyboard, unlike Native; tapping a control repeated the same failure after D61/D63 rounds.
- **Root cause**: `dom-adapter.ts` rewritten the whole region via `host.innerHTML` whenever reactive state changed; gallery focus/blur handlers mutated state, and a blur-triggered microtask flushed before the second input received focus, replacing the input DOM nodes and dropping focus/keyboard. Old JSDOM tests focused inputs synchronously after tick and did not model mobile focus ordering.
- **Solution**: incremental keyed DOM morph (`patchChildren`/`patchNode`) reusing existing input elements by `data-key`/`data-omnilet-input-key`, patching attrs/text/children in place, preserving value/selection; restore focus/selection only for keyed moves; keep innerHTML fallback for fake docs without DOM APIs.
- **Verification**: compiler test `keeps input node identity when blur-driven state flush happens before second focus` (red before fix) → green; iOS `testGalleryWebInputFocusSwitchKeepsKeyboard` (red before fix) → green; Android `mobile_gallery_web_regression.py` 20/20 including second focus/keyboard/text (red before fix); compiler 33 files/281 tests.
- **Forbidden**: replacing focused input DOM nodes via `innerHTML` during a focus transition; relying on programmatic `.focus()` after destroying/recreating nodes to preserve mobile keyboard.

## PIT-55: iOS WebKit default tap highlight flashes gray on tapped inputs (2026-12-30)
- **Symptom**: tapping an input in iOS Web Gallery briefly flashed a gray overlay over the field before focus settled; Android Web and Native did not.
- **Root cause**: WebKit's default `-webkit-tap-highlight-color` (semi-transparent gray) paints a transient tap highlight on interactive elements; the shared CSS reset cleared `outline`, `appearance` and `background` but not the tap highlight color.
- **Solution**: add `-webkit-tap-highlight-color: transparent;` to the shared `html, body, button, input, a, [role="button"]` rule in `compiler/src/codegen/html.ts` and mirror it in the iOS legacy injected CSS (`ContainerView.swift`). Keep existing border/background/outline reset; no JS workaround.
- **Verification**: compiler `html.test.ts` asserts the generated base CSS contains the rule; golden HTML/manifest refreshed; compiler 33 files/281 tests; iOS full gallery acceptance `pixi run test-ios-gallery-zoom` (9 UI + 7 unit tests); Android regression 20/20; mac parity gate green.
- **Forbidden**: relying only on `outline:none`/`appearance:none` to suppress iOS tap highlight; fixing this only in Gallery CSS instead of the shared base reset.

## PIT-56: Host shell and page CSS owning independent responsive breakpoints produced duplicate navigation on tablet landscape (2026-12-30)
- **Symptom**: iPad landscape showed two navigation columns: the host shell sidebar plus Gallery's own `.menu`; portrait and phone layouts looked different from desktop.
- **Root cause**: iOS/Android host shells chose tablet/phone layout from their own dp/pt thresholds (600/500; 164pt sidebar), while Gallery CSS independently switched at `max-width: 899px` and hid `.menu` only below 899. On iPad landscape the shell left a 916px content viewport (>899), so the page rendered its desktop menu too; a second issue was `.menu { display: none }` on standalone H5 relying on the demo shell.
- **Solution**: adopted D65 (A+D): app owns one adaptive navigation (compact top tabs / medium rail / expanded sidebar); host shells keep only the top app bar and full-width surface; breakpoints and dimensions come from `packages/rule-schema/layout-tokens.json` and are checked across CSS/HMI/iOS/Android.
- **Verification**: `python3 scripts/gen_layout_tokens.py --check`; compiler 281 tests; iPad real `scripts/test_ios_gallery_zoom.sh` 9 UI + 7 unit green; Android real `mobile_gallery_web_regression.py` 20/20; `python3 scripts/gallery_parity.py` ok.
- **Forbidden**: letting host shell and page CSS each define navigation ownership or breakpoints independently; hiding a page's only navigation below a breakpoint in anticipation of a demo shell.

## PIT-57: Some Android 11/MTK devices suppress the WebView sandboxed renderer process on cold start (2026-12-30)
- **Symptom**: on DW_M81 (Android 11, WebView 90.0.4430.210) the WebView stayed blank in Web mode; CDP `/json` listed the page URL, but `Runtime.evaluate` timed out; logcat showed `ActivityManager: bringUpServiceLocked, suppress to start service!` and `cr_ChildProcessConn: Fallback to ... SandboxedProcessService1` repeatedly.
- **Root cause**: the device ROM's ActivityManager suppresses the isolated WebView renderer service during cold start (even after deferring `loadUrl` until window focus/resume); `new WebView`/renderer startup never completes and the app process itself stays healthy. This is device/OS behavior, not gallery JS.
- **Solution**: for this test device use the device-side WebView multiprocess setting: `adb shell cmd webviewupdate disable-multiprocess` (restore with `enable-multiprocess`). Keep the app code clean; do not add timing hacks such as post-delayed loadUrl. Re-test Web/Native gallery flows after toggling.
- **Verification**: `adb -s <serial> shell cmd webviewupdate disable-multiprocess`; expect logcat `page started`/`page finished` and `servePackage` responses, `mobile_gallery_web_regression.py --serial <serial>` 20/20; on real Android WebView page renders and input/rotation/Native all pass.
- **Forbidden**: treating a blank WebView on such a device as an app rendering bug; leaving `disable-multiprocess` on without recording the restore command.

## PIT-58: iOS real-device build/launch requires the full trust + signing + keychain + device-trust chain (2026-12-30)
- **Symptom**: `xcrun devicectl list devices` first showed `unavailable` / `pairingState=unsupported`; later build failed `Signing for OmniLetDemo requires a development team`; `xcodebuild` hung at codesign until a macOS keychain dialog was approved; install succeeded but launch failed `profile has not been explicitly trusted by the user`; an auto-locked iPad makes `xcodebuild test` hang on `Unlock xuewen的iPad to Continue`.
- **Root cause**: physical iOS needs Developer Mode + USB Trust, an Xcode Apple ID Team with automatic signing and provisioning, macOS keychain consent for the Apple Development private key, device-side trust of the developer app, and an unlocked screen during XCUITest. macOS needs no vendor driver; Xcode 26.5 `devicectl` is sufficient.
- **Solution**: unlock/Trust -> enable Developer Mode -> Xcode Settings > Accounts add Apple ID -> select the same Team for `OmniLetDemo`, `OmniLetDemoTests`, `OmniLetDemoUITests` -> approve the `codesign` keychain dialog (Always Allow) -> on device Settings > General > VPN & Device Management trust the Apple Development app -> keep the device unlocked/awake; use Team ID `DEVELOPMENT_TEAM=...` and real UDID for `xcodebuild`.
- **Verification**: `xcrun devicectl list devices` shows `connected`; `xcrun devicectl device info details --device <id>` shows `developerModeStatus: enabled`, `pairingState: paired`, `tunnelState: connected`, `ddiServicesAvailable: true`; `security find-identity -v -p codesigning` lists Apple Development; `OMNILET_IOS_DEVICE=1 OMNILET_IOS_UDID=<udid> DEVELOPMENT_TEAM=<team> bash scripts/test_ios_gallery_zoom.sh` passes.
- **Forbidden**: asking for or printing Apple ID passwords/2FA codes; adding osx-64 to `pixi.toml` for this; claiming real-device pass from simulator green.

## PIT-59: iOS 26 real WebView exposes DOM buttons to XCUITest and makes label queries ambiguous (2026-12-30)
- **Symptom**: iPad real UI tests failed `Failed to tap "Input" Button: Multiple matching elements found` because `app.buttons["Input"]` matched both the host shell button and the WebView DOM menu button; after switching to page-owned navigation, native HMI tests also needed responsive coordinate targets and tests failed when a previous test left the device landscape.
- **Root cause**: real iOS WebView accessibility exposes HTML `<button>` labels alongside native controls; host shell and page both had labels like `Input`/`Text`; fixed `0.296` screen coordinates only fit one device/layout; orientation is device-global state.
- **Solution**: give host controls stable accessibility identifiers (`shell-Native`, `shell-Web`, `shell-More`) and `hmi-view` for native surface; test Web navigation via `webView.buttons[label]` (wait for heading `Gallery section: <lower>` after tap); test Native navigation via `hmi-view` normalized coordinates computed from the compact/medium/expanded token geometry; set `XCUIDevice.shared.orientation = .portrait` in `setUp`.
- **Verification**: real iPad `testGalleryMobileWebRegression`, `testGalleryNativeSwitchAndStateRetention`, `testGalleryNativeInput`, `testGalleryWebZoomGesturesDoNotZoom` pass in `TEST SUCCEEDED`; Android uses CDP rects + HMI coordinates and passes 20/20.
- **Forbidden**: querying `app.buttons["Input"]` without a unique identifier when WebView content can expose the same label; relying on a hard-coded screen coordinate or previous-test orientation.

## PIT-60: Android arm64 JNI build needs spaced bindgen flags and pipefail-safe version lookup (2026-12-30)
- **Symptom**: adding `--abi arm64-v8a` failed in two ways: rquickjs bindgen received target triple `aarch64-unknown-linux-android26-I/.../include` (invalid version), and building on macOS exited 56 from `curl` while resolving the Rust channel date under `set -euo pipefail`.
- **Root cause**: shell conditional expansion `${VAR:+ -I$VAR}` needs a literal leading space before `-I`; `curl | awk '/date/ {print; exit}'` closes the pipe early and `pipefail` turns curl's SIGPIPE into rc 56.
- **Solution**: add the space in `scripts/build_android_jni.sh` for both `-I` and `-isystem` branches; make `awk` consume the whole channel TOML and print in `END`; install/provide the `aarch64-linux-android` Rust std target and use the NDK `aarch64-linux-android26-clang` linker.
- **Verification**: `bash scripts/build_android_jni.sh --flavor lite --with-hmi --abi arm64-v8a` succeeds and emits `jniLibs/arm64-v8a/libomnilet_android.so`; Gradle `-PomniletAbi=arm64-v8a` builds the APK and real-device regression 20/20.
- **Forbidden**: substituting sed for the script fixes; removing `pipefail` to hide the curl error.

## PIT-61: linux-64 pixi workspace makes `./omnilet.sh mcp ...` fail on macOS (2026-12-30)
- **Symptom**: `./omnilet.sh mcp setup` on macOS died in pixi with `unsupported-platform` (`osx-64` not in `platforms = ["linux-64"]`); after adding `osx-64` it failed lock/solver (`Lock-file version 7` newer than local pixi 0.67.2, postgresql `__osx >=13.3`).
- **Root cause**: D52 keeps the pixi workspace linux-64 only and uses native host tooling on macOS, but only the `gallery` tasks had a Darwin bypass in `omnilet.sh`; `mcp`/`agents` still passed through `pixi run`. `mcp-cli.py` also counted pixi-only seats (local-serena) as mandatory failures even when the workspace does not support the host platform.
- **Solution**: `omnilet.sh` routes `mcp`/`mcp-setup`/`mcp-status` and `agents`/`agent-sync` directly to `python3` on Darwin; `mcp-cli.py` reads `[workspace].platforms` and marks a missing pixi env as skipped/unsupported when the host platform is not in the workspace list (Linux behavior unchanged: still a failure). Do not add `osx-64` to `pixi.toml` (D52).
- **Verification**: `./omnilet.sh mcp setup` exits 0 and reports `local-serena - skipped (...)`, npm seats `ok`; `scripts/test_entry_contract.py` (Darwin fake-uname routing) and `scripts/test_mcp_gate.py` (platform support mapping) pass; `bash -n omnilet.sh`.
- **Forbidden**: adding `osx-64` to `pixi.toml` to make macOS commands work; treating a platform-unsupported pixi-only seat as an install failure on that host.
