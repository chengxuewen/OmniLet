# Tool Routing — exploration division of labour

> Defines boundaries, not priorities: the host's own search commands are not overridden.
> On-demand on purpose (T1.8) — read before a non-trivial search, not every turn.

| Query type | Tool | Why |
|---|---|---|
| Exact text / known symbol / exact citation | native grep / LSP `findReferences` | fastest, explainable (~20 ms class) |
| Call paths / impact surface / pre-edit blast radius / trait dispatch | LSP (rust-analyzer; `local-serena` — the LSP-backed seat, enabled) | type-system-backed; resolves what a text index cannot |
| Unfamiliar-area survey / cross-file structure | `codegraph_explore` (`local-codegraph`) | one call returns related symbols + call paths; confirm ambiguous names with LSP before editing |
| Browser-facing runtime behaviour / console / network | playwright (`local-playwright`) | only face that sees the running page; procedure owned by `browser-testing` |

## Constraints

- Source returned by any MCP tool **counts as a read** — do not re-read the same file.
- **One retrieval path per question.** Running two retrieval tools for the same question is
  forbidden (double tokens, zero gain). If the first path fails, switch — do not stack.
- A tool result is evidence only if it names the file and line; a summary without an anchor is a
  claim (see edit-safety §41).
- This repo has no media plane and no Qt face: the weaknet/Qt rows of the upstream table do not
  apply here and were deliberately not ported.
