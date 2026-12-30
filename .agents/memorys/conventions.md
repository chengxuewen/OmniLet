# OmniLet Conventions & Constraints

> Inherited from the predecessor project's general methodology (C1/C9; the full VisiaEngine store, including C15-C24 engine-specific constraints, is archived read-only at `.refinfo/VisiaEngine/.agents/memorys/conventions.md`). New conventions take the smallest free slot (C2, then C3, ...).

## C1: Architecture-decision comparison format

**Constraint**: any architecture discussion involving option choice must enumerate, per option:
- **Pros/cons**: the advantages and disadvantages of each option
- **Sources/references**: the existing systems / open-source projects / industry practices borrowed from
- **Impact**: what choosing that option implies for subsequent development
- **Recommendation**: an explicit recommendation with reasons

Listing options for the user to choose without the above analysis is forbidden.

## C2: Conversation symbol ban - circled numbers forbidden

**Constraint**: in all user-facing replies (and docs intended for the user's eye), NEVER use circled-number characters (U+2460 U+2461 ... U+24FF) or similar dingbat glyphs - they render illegibly in the user's environment (user ruling 2026-10-21). Use plain ASCII instead: `A / B / C` for option cards, `1. 2. 3.` for ordered lists, `-` for bullets. Applies to adjudication cards, brainstorming questions, status tables - everywhere.

**Check**: `printf '%s' "$REPLY_TEXT" | grep -qP '[\x{2460}-\x{24FF}]'` must find nothing.

## C3: Ruling landing = all-surface sync (prevents adjudicated questions from being reopened)

**Constraint**: in the SAME turn a D-ruling lands in decisions.md, grep the old wording and sync every document surface that carries the ruling (specs / reference profiles / README / status); an unsynced old text is the trap that reopens an already-adjudicated question in a later session (twice evidenced in this repo: after D10 ruled the Vue family, dsl-spec §1 still said "leaning wx: to be finalized" and the lead reopened the settled question on that basis; during D21, a mis-stated uni-app v3 precedent was itself overturned by a deeper profile read). The reverse discipline holds equally: **before opening a new adjudication, grep decisions.md to confirm the question has not already been ruled**.

**Check**: `grep -rn "<old-ruling keyword>" docs/ .agents/` lands in the same commit as the new decisions entry (visible via `git show --stat`).

## C4: Repo language boundary — every tracked byte is English, Chinese lives in AI-session chat (2026-11-06 D23 ruling 14-B; scope widened 2026-12-14 by D27)

**Constraint**: every tracked byte a human reads is English — docs (including `crates/*/SDD.md` and `compiler/README.md`), memory ledgers, rules, skills, plan records under `docs/plans/`, and comments in tracked source/config. Chinese exists in exactly one place: AI-session conversation. The exceptions are functional classes, not debt:

- **product data**: compiler diagnostic copy (`message`/`hint`, product output for Chinese DSL authors) and Chinese trigger phrases/data inside `.agents/` stay by **per-line markers** `<!-- c1:allow:trigger -->` or `<!-- c1:allow:vocab -->`; skill files have no file-level exemption, and `.agents/` code comments are scanned
- **verbatim quotations**: user-ruling wording kept inside a decisions entry as evidence
- **historical archives**: none under `docs/` since D33 (2026-12-15) — the former Chinese profiles, plan records and `.zh.md` originals were translated or deleted, their originals live only in git history (outside docs, dated ledgers follow the quotation/product-data classes)
- **the product name** 万应, which stays inside English prose outside `docs/` by the terminology ruling
- **pre-C2 ledger formatting**: circled digits in entries written before the ban — append-only history, never rewritten

**Check**: `pixi run language-gate` scans every `*.md` under `docs/`, `.agents/`, `crates/`, `compiler/`, `.sisyphus/` and the repo root, plus comment lines in tracked source/config (the exemption lists live in the script; a file leaves `GRACE` the moment it is migrated). `gate-prose` deliberately keeps the narrower corpus of live docs — plan records cite the counts and paths of the day they were written, so machine predicates over them red a defect-free artifact (PIT-9).

## C9: Automatic lesson consolidation

**Constraint**: problems, lessons, and experience discovered during development must be proactively written into the corresponding memory documents within the same session turn.

| Situation | → File to update |
|------|-----------|
| bug found / pitfall hit | `pitfalls.md` (symptom + root cause + solution + verification — all required) |
| user corrects AI behavior | `conventions.md` (new constraint, C{n} numbering) |
| architecture/config decision | `decisions.md` (D{n} numbering + rationale + impact) |
| project state change | `status.md` (date, Phase, test counts) |
| coding pattern / anti-pattern | `rules/common/coding-style.md` |
| security-related lesson | `rules/common/security.md` |
| edit-tool usage lesson | `rules/common/edit-safety.md` |

**Principle**: don't wait for the user to ask. Once a consolidatable experience is recognized, update proactively. Better over-record than omit.

**Registered voids (intentional numbering gaps)**

## C10: Docs tree placement — living specs, plans, records, tool state (2026-12-14, D28)

**Constraint**: living narrative sits at `docs/*.md`; contracts under `docs/contracts/`, acceptance under `docs/acceptance/`, module index under `docs/modules/`, governance under `docs/governance/` (D33); reference under `docs/reference/`; a round plan is `docs/plans/<slug>/PLAN.md` with attachments only when length earns them; delivered rounds move to `docs/plans/_archive/` by `git mv`; plan records are out of the prose predicates but never out of the language rule; tool directories (`.omo`, `.sisyphus`, `.superpowers`) hold no project content. State authority = the index row plus the plan header, never checkbox counts.

**Check**: the placement matrix and its six rules are in `docs/AGENTS.md`; index coverage, `git ls-files .omo .sisyphus .superpowers`, and the fresh-clone leg are in the plan's acceptance table.

## C11: decision-lenses Lens 1 requires live web search, not model memory (2026-12-18, user ruling)

**Constraint**: every option set presented for a ruling (adjudication card, A/B/C design pick) MUST run web search for the community/mainstream-practice lens and record executed queries plus opened URLs and access date with the evidence-caliber column. "model knowledge" is only a declared fallback when network search is unavailable or returns no source (state queries attempted), never the default. The `decision-lenses` skill carries the operational steps.

**Check**: each option card's Lens 1/Sources names at least one executed search query and at least one opened primary URL when network is available; `grep -n "Web search is mandatory" .agents/skills/decision-lenses/SKILL.md` finds the requirement.

## C5: intentional void — id never used; gap kept so history is append-only and never renumbered
## C6: intentional void — id never used; gap kept so history is append-only and never renumbered
## C7: intentional void — id never used; gap kept so history is append-only and never renumbered
## C8: intentional void — id never used; gap kept so history is append-only and never renumbered

## C12: User-reported runtime bug fixes need observed red -> green proof (2026-12-30, user correction)
- **Constraint**: a fix for a user-visible runtime behavior is not complete until an automated test has been observed FAILING on the unfixed code and PASSING after the fix. A test that is green before the change (e.g. XCUITest `doubleTap()` for WKWebView zoom) must be replaced or supplemented with a red-capable probe (pinch gesture/frame assertion, viewport meta assertion) before reporting success.
- **Check**: run the targeted regression test before applying the fix (or temporarily revert the fix) and save the failing log; the acceptance script (`bash scripts/test_ios_gallery_zoom.sh` / `pixi run test-ios-gallery-zoom`) must pass after. Evidence example: `docs/plans/_archive/mobile-typography-parity/evidence/ios-zoom-pinch-red.log` vs `ios-gallery-zoom-acceptance.log`.
- **Precedent**: iOS Web double-tap zoom survived D61 because both the CSS-only approach and the first `doubleTap()` UI test gave a false green; the pinch probe failed red before D63.
