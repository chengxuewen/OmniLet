---
name: decision-lenses
description: "Three lenses that are ALWAYS ON whenever options are put to the user for a choice: community/mainstream practice (web-searched, with an evidence-caliber column), long-term evolution across version horizons, and an explicit most-reasonable-option stand. Use when the user says '社区/主流项目做法?', '长远考虑', '最合理优雅方案?', 'community practice', 'long-term', 'most reasonable option', or whenever any A/B/C option set is presented for a ruling."  # <!-- c1:allow:trigger -->
type: process
notes: "the full form of convention C1; C1 stays the always-on floor"
---

# decision-lenses — The Three Default Lenses on Any Option Set

> This repo already has the floor: convention C1 requires every architecture option set to carry
> pros/cons, sources, impact and a recommendation. C1 is terse because it loads every turn. This
> skill is the full form — the three lenses that C1's one-line "sources" and "recommendation"
> bullets are compressing. C1 is never weakened by this skill; it is expanded when a real ruling
> is on the table.

## The three lenses (default-on, not opt-in)

Every message that presents options for a choice — an adjudication card, a dependency pick, a
design A/B/C, a "which one should we use" — carries all three, or names in one line why one is
empty. A lens that does not apply is declared, not silently skipped.

### Lens 1 — Community / mainstream practice, web-searched, with an evidence-caliber column

A comparison of what real projects actually do. **Web search is mandatory before writing this
lens.** Use the host's web search/fetch tools, record the queries you ran, and open at least one
primary source for each mainstream-practice claim when network access works. Never default to
model memory; a remembered claim is not a search.

| Caliber | Meaning | Required evidence in the card |
|---------|---------|-------------------------------|
| in-repo first-hand | a file and line in this repo | `path/to/file:line` |
| upstream source read | official docs, spec, project config or issue opened this session | URL + section/title + access date |
| documented, not read | search result/snippet read but the page was not opened | URL + snippet; never cited as spec text |
| model knowledge (fallback only) | network unavailable or search returned no source | explicit "web search unavailable/failed/found none" + the queries attempted |

Mandatory search procedure (apply before sending the card):

1. Run at least one web search query for the community-practice question (official docs,
   established CI/CD projects, specs, or public repo configs).
2. Open at least one primary source with the fetch/index tool when network allows; record URL,
   section/title, and access date in `Sources` or the Lens 1 table.
3. Label every row's caliber. If search is unavailable or finds nothing, say so with the queries
   attempted and mark rows `model knowledge (search unavailable)`; never silently fall back to memory.
4. A recommendation built only on model knowledge must be flagged and must not be described as
   "community/mainstream practice".

### Lens 2 — Long-term account, anchored to a horizon

Each option's evolution across this repo's horizons — the MVP, the next slice, v2. Name the anchor
(MVP checklist, a D-entry, a version). For each option:

- what it locks in now,
- what it costs to reverse later,
- where it breaks under growth (more targets, more crates, a second host).

An option that only looks good at today's scale is named as such. "This is fine for now" is a
legitimate answer **only** when paired with the trigger that will force a revisit.

### Lens 3 — Most-reasonable-option stand

An explicit recommendation with a one-line reason. Where there is genuinely no discretion, say
**no-contest** and just do it — do not stage a fake choice to look thorough. A withheld
recommendation ("up to you") is not neutral; it pushes the cost of the decision back onto the user
without the analysis that would make it cheap.

## Where the lenses apply

- `adjudication-walkthrough`: every card carries the lenses by default. They are **content**
  requirements; the seven-part template and the one-at-a-time protocol still govern presentation.
- Any ad-hoc option set outside a formal walk (dependency choice, config pick, library A vs B).
- `expert-panel-review`: panel roles declare each finding's evidence caliber with lens 1's column.

## Trigger phrases (the manual fallback)

The lenses are default-on, so these phrases should rarely be needed. When one is, it means a lens
was omitted and the user is summoning it — re-present the **same** option set with the missing lens:

- "社区/主流项目做法?" / "community practice" → lens 1 only. <!-- c1:allow:trigger -->
- "长远考虑" / "long-term" → lens 2 (and 3 if also missing). <!-- c1:allow:trigger -->
- "最合理优雅方案?" / "most reasonable option" → lens 3, stated before any further analysis. <!-- c1:allow:trigger -->

A fallback re-presentation is ONE message about the SAME options. It is not a new adjudication and
not permission to add options.

## Rationalizations (anti-excuse)

| Excuse | Rebuttal |
|--------|----------|
| "The user didn't ask for community comparison" | The lenses are default-on. Omitting one is the deviation that has to be declared. |
| "It's an internal decision, web search does not apply" | Lens 1 still requires a search for what established projects/CI systems do; run the queries or declare network failure with the queries attempted. |
| "I remember how GitHub/GitLab/other projects do it" | Memory is not a source. Search, open at least one primary source, and label the caliber with URL + access date. |
| "I don't have time to open the page, I'll cite from memory" | Labeling it model knowledge does not excuse skipping the search; search is mandatory and model knowledge is only a declared offline/no-source fallback. |
| "I'll stay neutral and let them pick" | Lens 3 always takes a stand or declares no-contest. Neutrality without analysis is offloading. |
| "Long-term doesn't apply to a small change" | Say so in one line and name what would make it apply. Silence is not a declaration. |
| "Adding the lenses makes every reply huge" | The lenses are three short blocks, not an essay. C1 already demands four of them. |

## Red Flags

- Lens 1 has no web-search record (executed queries + URLs) when external practice is claimed.
- A community table with no evidence-caliber column, or one where every row is "model knowledge".
- A mainstream-practice claim with no URL or opened source, or a search never attempted.
- A long-term paragraph with no horizon anchor ("eventually", "in the future", no version).
- "Recommendation: either works" with no stand or no no-contest call.
- Options presented one at a time (that is `adjudication-walkthrough`'s job) but with the lenses
  dropped because "it's just one card".
- A lens silently omitted with no one-line declaration of why.

## Verification (evidence)

Before sending an option set, check it against this list — the check is the artifact:

- [ ] Lens 1 web search actually ran; the card lists the queries + opened URLs + access date
  (or an explicit search-unavailable/failed note with the queries attempted).
- [ ] Every mainstream-practice row carries a caliber label and URL when network works; model
  knowledge appears only as a declared offline/no-source fallback.
- [ ] Lens 2 present with a named horizon (or a declared no-impact line).
- [ ] Lens 3 present: a stand, or an explicit no-contest.
- [ ] If the walk is one-at-a-time, the seven-part template still governs presentation.

## Relations

| Skill | Boundary |
|-------|----------|
| `adjudication-walkthrough` | the *protocol* (one card at a time, seven parts); this skill supplies the content lens its Sources/Recommendation slots require |
| `think-before-act` | the *decision gate* — whether to ask at all; the lenses apply once options are being presented |
| `source-driven-development` | lens 1's first-hand evidence comes from that skill's verification discipline; cite what was opened, not what is remembered |
| `expert-panel-review` | panel roles use the caliber column as their shared evidence standard |

## Relation to convention C1

C1 stays as-is: the always-on floor that every architecture option set carries pros/cons, sources,
impact and a recommendation. This skill does not replace C1 and C1 is not amended to point here —
they coexist, C1 as the floor, this skill as the full form for a real ruling. If C1 and this skill
ever disagree, C1 wins, because C1 is what loads every turn.
