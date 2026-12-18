# docs/plans — round plans (one directory per round)

> **Authority**: this table plus each plan's own header line. `.agents/memorys/status.md` and the plan rows
> in `AGENTS.md` restate it; they are not the source. Delivered is judged by state here, never by checkbox
> counts (F4).
> Convention (F1): one `PLAN.md` main document per directory; `design.md`, `tasks.md`, `evidence/` are
> attachments, present only where length earns them. New plans are English (C4); plans cite ruling ids
> instead of pasting Chinese (F-A).
> Archiving (F3/F4): delivered rounds move to `_archive/` by `git mv` in the commit that closes them; names
> are slugs, never date-prefixed.

| Slug | Main doc | State | Opened | One line |
|---|---|---|---|---|
| [mvp-long-range](mvp-long-range/PLAN.md) | [PLAN.md](mvp-long-range/PLAN.md) | ⏳ planned | 2026-12-18 | remaining long-range sequence after Phase 4 delivery: Phase 5 B0-B4, conditional platform/human/deferred tracks C1-C6, post-MVP Track H D1-D3; Phase 4 archived with D44 blocked set; sequencing only, phase plans remain authority |
| [_archive/testlab-unified-cli](_archive/testlab-unified-cli/PLAN.md) | [PLAN.md](_archive/testlab-unified-cli/PLAN.md) | ✅ delivered | 2026-12-18 | unified testlab env/cache/provider CLI: registry, help, env/cache/provider commands, testlab-accept/gate-testlab, manual; 6/6 acceptance, ci 23 checks |
| [mvp-roadmap](mvp-roadmap/PLAN.md) | [PLAN.md](mvp-roadmap/PLAN.md) | ▶ active | 2026-12-17 | MVP phase roadmap + automated UI/E2E acceptance gates + provider-based test lab track; D36-D44 rulings recorded; Phase 0/1/2/3 delivered; Phase 4/5 plans drafted, execution gates closed |
| [_archive/mvp-phase4](_archive/mvp-phase4/PLAN.md) | [PLAN.md](_archive/mvp-phase4/PLAN.md) | ✅ delivered | 2026-12-17 | Phase 4 Android-first mobile host, C ABI v1, engine matrix, dual channels, Worker L1/L2, TL-1/TL-3 gates; Tasks 4.1-4.5/4.7 delivered, Task 4.6 macOS-gated/blocked, D44 blocked/unverified list recorded; evidence under `mvp-roadmap/evidence/phase4/` |
| [mvp-phase5](mvp-phase5/PLAN.md) | [PLAN.md](mvp-phase5/PLAN.md) | ▶ active | 2026-12-17 | Phase 5 perf harness (lite probe), R3 golden baseline/whitelist, R2/R3 red-lines, F3 release gate, accept-mvp manifest, manual gates and security review; B0 review + 8 adjudications complete (D46), execution gate OPENED by user 2026-12-18; Tasks 5.1-5.4 executed, plan remains active with 4 open entries (iOS, Android V8, A1 manual gate); G1 lite and B0 dev-shell pass after fresh verification; A2 automated browser matrix partial green (Chromium/Chrome/Edge/Firefox/WebKit 6/6, human sign-off pending); G2 standard V8 baseline measured/locked/backfilled per D47 (6.319ms / 17.223MB / 50312032B); F1 local T1 gates scoped as CI per D48 (fresh test-unit rc=0; ci.yml runner-unverified risk recorded); R1/F2/F3 green via host Linux JSC C API per D49 (iOS glue remains blocked); A2 closed for MVP per D50 (automated browser matrix + documented unavailable hosts) |
| [_archive/mvp-phase3](_archive/mvp-phase3/PLAN.md) | [PLAN.md](_archive/mvp-phase3/PLAN.md) | ✅ delivered | 2026-12-17 | console backend/auth/audit/ops + sign-only service + release/canary + React UI + HTTP update + full-chain E2E; evidence under `mvp-roadmap/evidence/phase3/` |
| [_archive/mvp-phase2](_archive/mvp-phase2/PLAN.md) | [PLAN.md](_archive/mvp-phase2/PLAN.md) | ✅ delivered | 2026-12-17 | signed appId + P3 permissions, P2 update/rollback, P1 distribution + G6 floor, D2 sandbox; evidence under `mvp-roadmap/evidence/phase2/` |
| [_archive/mvp-phase0](_archive/mvp-phase0/PLAN.md) | [PLAN.md](_archive/mvp-phase0/PLAN.md) | ✅ delivered | 2026-12-17 | phase 0 closeout, local acceptance aliases, clean-env gate, testlab doctor scaffold; evidence under `mvp-roadmap/evidence/phase0/` |
| [_archive/mvp-phase1](_archive/mvp-phase1/PLAN.md) | [PLAN.md](_archive/mvp-phase1/PLAN.md) | ✅ delivered | 2026-12-17 | window-form spike (B: CEF native window), B0 windowed Linux host, testlab linux-host UI/E2E harness; evidence under `mvp-roadmap/evidence/phase1/` |
| [_archive/package-signature](_archive/package-signature/PLAN.md) | [PLAN.md](_archive/package-signature/PLAN.md) | ✅ delivered | 2026-12-14 | detached signature + file hashes: six tamper shapes refused, C3 ticked, release key gate measured |
| [_archive/docs-tree-reorg](_archive/docs-tree-reorg/PLAN.md) | [PLAN.md](_archive/docs-tree-reorg/PLAN.md) | ✅ delivered | 2026-12-14 | plans get one home: gate wiring, the move, cleanup — fresh clone green |
| [compile-slice1](compile-slice1/PLAN.md) | [PLAN.md](compile-slice1/PLAN.md) | ▶ active | 2026-10-21 | WeChat end-to-end thin slice; machine tiers green, A1 human tier open |
| [_archive/slice2-web-container](_archive/slice2-web-container/PLAN.md) | [PLAN.md](_archive/slice2-web-container/PLAN.md) | ✅ delivered | 2026-10-26 | web + container targets; browser tier green 2026-12-14; archived 2026-12-17 (residual T4 browser matrix in mvp-checklist) |
| [container-core-wry](container-core-wry/PLAN.md) | [PLAN.md](container-core-wry/PLAN.md) | ⏳ planned | 2026-10-20 | wry-based standard-mode host, first Renderer consumer |
| [_archive/agent-governance-hardening](_archive/agent-governance-hardening/PLAN.md) | [PLAN.md](_archive/agent-governance-hardening/PLAN.md) | ✅ delivered | 2026-12-16 | reference-repo parity delivered: host config, models, MCP, repo-audit, 6 new gates (ci 22), memory rotation, language markers, quotas, observability, cleanup; ci-all 0/22 |
| [_archive/docs-english-restructure](_archive/docs-english-restructure/PLAN.md) | [PLAN.md](_archive/docs-english-restructure/PLAN.md) | ✅ delivered | 2026-12-15 | docs English-only + reference-repo tree; 17 profiles + 9 records translated; exemptions retired empty |
| [_archive/agent-governance](_archive/agent-governance/PLAN.md) | [PLAN.md](_archive/agent-governance/PLAN.md) | ⛔ superseded | 2026-11-09 | superseded by agent-governance-parity (R2); 14 boxes untouched |
| [_archive/agent-governance-parity](_archive/agent-governance-parity/PLAN.md) | [PLAN.md](_archive/agent-governance-parity/PLAN.md) | ✅ delivered | 2026-12-14 | full agent-governance port; 59/59, fresh clone green |
| [_archive/cef-backend](_archive/cef-backend/PLAN.md) | [PLAN.md](_archive/cef-backend/PLAN.md) | ✅ delivered | 2026-10-20 | CEF standard-mode backend, T1-T11 |
| [_archive/scaffold-monorepo](_archive/scaffold-monorepo/PLAN.md) | [PLAN.md](_archive/scaffold-monorepo/PLAN.md) | ✅ delivered | 2026-10-19 | monorepo skeleton, toolchain pins, PolyOrch wiring |
