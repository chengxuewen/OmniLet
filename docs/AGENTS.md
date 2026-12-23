# docs/ — design baseline & reference library

OmniLet's single source of product/engineering truth; the only project content until source code exists (post-D5).

## WHERE TO LOOK

| Task | Location | Notes |
|------|----------|-------|
| Product definition / scope | `whitepaper.md` | v1.1 (D51: external mini-program targets retired; high-performance embeddable runtime + industrial HMI/configuration); English-only since 2026-12-15 (D33); content edits only via decision |
| Engine/container tech | `tech-whitepaper.md` | V4.0.1, user ruling (D3+D5): Rust dual-mode render, three-engine matrix, flavor-split metrics |
| Architecture invariants (6) | `architecture.md` header | outrank all diagrams; ③ carries reference-library evidence |
| Technology selections | `architecture.md` §⑦ | table complete (D3/D5/D6/D12–D14); D12-add2/D16/D18 errata applied 2026-12-14 — never cite the pre-errata rows |
| Contracts (DSL / dev-shell / test matrix) | `contracts/dsl-spec.md`, `contracts/devtools-spec.md`, `contracts/test-matrix.md` | living contracts: DSL template/units/negative-list, B0 dev shell, 4-tier test pyramid + red-lines |
| MVP done-definition | `acceptance/mvp-checklist.md` | 21 acceptance + 7 exclusions; entry change = new decision |
| Module docs index | `modules/README.md` | implemented modules only (container SDD, compiler README); no placeholder pages |
| Agent-governance surface map | `governance/governance-surfaces.md` | one page: surface → generator → gate → truth source (D25) |
| Round plans / status index | `plans/README.md` | one directory per round; authority = the index plus each `PLAN.md` header (D28) |
| Competitor profiles | `reference/README.md` index → 23 profiles | 6 groups: hosts / benchmark / frameworks / engines / webview / native-runtime; English-only dated snapshots (D33) |

## CONVENTIONS (this dir only)

### Plan tree rules (D28, 2026-12-14)
1. **One main document**: `plans/<slug>/PLAN.md`. `design.md`, `tasks.md`, `evidence/` are attachments only
   when length earns them — never three co-equal documents.
2. **One status authority**: the index row plus the plan's own header line. `status.md` and the `AGENTS.md`
   rows restate them; they never decide. Delivered is judged by state, never by checkbox counts.
3. **English-only, no exception list**: `docs/` is English-only (D33, 2026-12-15) — the former Chinese
   profiles, plan records and `.zh.md` originals were translated or deleted; the gate's `RECORD` list is
   empty and any future named exemption needs a ruling. An evidence directory **does not inherit** an
   exemption. New plans are English, and a ruling quotation goes into `decisions.md`, never into a plan.
4. **Archive by move**: delivered rounds `git mv` into `plans/_archive/` in the commit that closes them;
   a later move of a named-exemption file updates the gate literal in the same commit.
5. **Index and guide stay checked**: `plans/README.md` and `README.md` are inside the prose corpus, so their
   links must resolve — every row's target is a relative markdown link.
6. **Ordering rule for this tree only**: a `PLAN.md` names the capability it is building, not a superseded
   path; if a clause leans on an open item, add it to the plan instead of a comment.

- **English-only docs** (D33, 2026-12-15): every file under `docs/` is English; the former Chinese originals live in git history. Content changes to the product definition still require a ruling first.
- **Machine anchors** (D24): no check may key off documentation wording — anchors are stable ids or table structure. A doc cell that some test greps is a contract, not prose (see PIT-9).
- **architecture.md invariants > diagrams**: diagrams are design goals (zero code exists); the invariants are the only committed part.
- **reference/ writing discipline** (in reference/README.md): snapshot date mandatory; same-day measured numbers only; `*UNCERTAIN*` for unverifiable claims; every takeaway names its target OmniLet module; dead projects documented as lessons (chameleon, kraken).
- **Cross-doc references**: cite by doc § (e.g. "tech-whitepaper §5.3"), never by line number (docs are edited).

## ANTI-PATTERNS

- Do NOT add new top-level docs (sdd/, tutorials/ etc. from the predecessor layout) before implementation exists to document — grow on demand. **Retired for `plans/` and `README.md` (D28) and for `contracts/`, `acceptance/`, `modules/`, `governance/` (D33)**: implementation exists (8 crates + the compiler), and these are real contracts, acceptance, module index or governance docs, not speculative scaffolding.
- Do NOT copy competitor facts between profiles; link instead (each profile is self-contained with its own snapshot date).
- Do NOT treat reference profiles as endorsement of their full architecture — each keeps only "useful to OmniLet" content.

## NOTES

- Profiling evidence clones live in `.refinfo/` (e.g. `.refinfo/kraken-repo/`); the profile files are the citable surface, the clones are disposable.
- Tech-stack rows in architecture.md §⑦ change only via decisions.md entries (D5 closed the last open row).
