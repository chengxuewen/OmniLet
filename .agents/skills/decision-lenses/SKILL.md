---
name: decision-lenses
description: "Three lenses that are ALWAYS ON whenever options are put to the user for a choice: community/mainstream practice with an evidence-caliber column, long-term evolution across version horizons, and an explicit most-reasonable-option stand. Use when the user says '社区/主流项目做法?', '长远考虑', '最合理优雅方案?', 'community practice', 'long-term', 'most reasonable option', or whenever any A/B/C option set is presented for a ruling."  # <!-- c1:allow:trigger -->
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

### Lens 1 — Community / mainstream practice, with an evidence-caliber column

A comparison of what real projects actually do. The column that matters is **how we know**:

| Caliber | Meaning | Example in this repo |
|---------|---------|----------------------|
| in-repo first-hand | a file and line in this repo | `crates/omnilet-container/SDD.md:CEF-14` |
| upstream source read | the vendored crate or spec was opened this session | ring's `signature::ED25519` read from `~/.cargo/registry/.../ring-0.17.14` (#22 discipline) |
| documented, not read | an official doc was cited but its text was not opened | "Serde's `#[serde(rename)]` per the docs" |
| model knowledge | remembered, nothing opened this session | "most projects use JCS for canonical JSON" |

The last two rows are honest labels, not failures — but a recommendation built *only* on model
knowledge must say so once. Presenting a remembered claim with the same weight as a read source is
the failure this column exists to prevent.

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
| "I don't have time to verify, I'll cite from memory" | Then label it model knowledge in the caliber column. A remembered claim is fine; a remembered claim dressed as a source is not. |
| "I'll stay neutral and let them pick" | Lens 3 always takes a stand or declares no-contest. Neutrality without analysis is offloading. |
| "Long-term doesn't apply to a small change" | Say so in one line and name what would make it apply. Silence is not a declaration. |
| "Adding the lenses makes every reply huge" | The lenses are three short blocks, not an essay. C1 already demands four of them. |

## Red Flags

- A community table with no evidence-caliber column, or one where every row is "model knowledge".
- A long-term paragraph with no horizon anchor ("eventually", "in the future", no version).
- "Recommendation: either works" with no stand and no no-contest call.
- Options presented one at a time (that is `adjudication-walkthrough`'s job) but with the lenses
  dropped because "it's just one card".
- A lens silently omitted with no one-line declaration of why.

## Verification (evidence)

Before sending an option set, check it against this list — the check is the artifact:

- [ ] Lens 1 present with a caliber label per row (or a declared reason it is empty).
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
