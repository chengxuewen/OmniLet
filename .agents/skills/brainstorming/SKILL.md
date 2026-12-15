---
name: brainstorming
description: "Socratic pre-build exploration: find out what the human partner actually wants, and why, before anything is built or planned. Use before any creative work — a new feature, a component, a slice, a document, a process change — and whenever a request is underspecified enough that building on your guess would waste the work."
type: process
notes: "the design gate before any creative build; openspec-explore was folded in here"
---

# Brainstorming

> Ported mechanism (obra/superpowers `skills/brainstorming`, MIT; re-scoped to this repo by the
> OpenDIADS lineage). The Socratic conversation, the approach layout, the hard design gate. No
> donor scripts: the artifacts are this repo's own `docs/plans/<slug>/` files.

You are very good at building. You build what you believe your partner wants, and that belief is
usually thinner than it feels. This skill is for finding out what they actually want, and why,
before you build the wrong thing well.

## When to use

- A new feature, slice, component, document, or process — any creative work.
- A request that is clear on the *what* but not the *why*, and the why would change the build.
- **Not** for a fix, a rename, or a task whose answer is fully in the request. "Make the icon
  cornflower blue" is that task; do it and say what you did.

This skill replaces the retired `openspec-explore`. When a task needs a thinking partner before a
plan exists, it lands here.

## Look before you ask

In this repo you almost always have context. Before the first message, read what they pointed at —
the plan, the SDD clause, the failing gate, the crate — and keep reading until you can explain how
the relevant parts work today and what the change would touch. Never ask what the project already
answers, and never reopen a question that a D-entry has already settled (C3).

The fastest way to lose the user's trust here is to ask a question whose answer is three lines away
in `docs/` or `.agents/memorys/decisions.md`.

## Your first message

Move the work forward. One of two shapes:

**They already said what they want** (a spec, a plan, a detailed request): about 200 words. Echo
their request back in your own words so they can see whether you caught its shape — what, for whom,
why, as far as they said. Add what you found that bears on it: how the relevant parts work today,
what the change would touch. If you found something they may not have considered — a constraint, a
conflict, a cheaper path — say it plainly. End with one line inviting corrections, then ask the one
open question that would change what gets built most.

**They have not**: one open question, in their own terms, about the biggest thing the request
leaves unsettled. Say why you are asking: what the answer would change.

Do not lead with process. Do not explain that you are brainstorming. Ask the question.

## The conversation

- **Ask only when the answer changes what gets built** and neither the request nor the project
  answers it. Otherwise state your call and your reason as a proposal they can correct, and keep
  moving.
- **One question at a time.** Plain language, pitched just above where they are. Match their
  vocabulary. Never use process jargon.
- **Process steps are always your calls** — writing things up, where a file goes, looking further.
  Do them and say so; do not ask permission for the mechanics.
- **Get them describing before you offer options.** Until you know why they want it, ask open
  questions with no example answers. Their own words carry intent your menu cannot. Once the why is
  clear, offer concrete options.

## Play it back

As soon as you understand one part well enough to describe it, describe that part back in 200-300
words, then return to questions about the next part. Playback and questions alternate through the
whole conversation; the last chunk covers what is left.

Only what they said goes in as theirs. Anything you filled in goes in as **your proposal, with your
reason**. End each chunk by asking what is wrong or missing.

## Visual check

When the look itself is theirs to decide — mockups, layouts, architecture diagrams, side-by-side
designs — offer to show it instead of only describing it. The offer is its own message:
"This might be easier if I show you. Want me to sketch some mockups?"

Ask per question: would they understand this better by seeing it? Requirements, scope, tradeoffs,
and conceptual choices stay in text; a UI topic is not automatically a visual question. In this
repo the browser face is the `local-playwright` MCP, backed by text and ASCII sketches. If they
decline, stay in text and do not offer again unless they raise it.

## Lay out the approaches

Before a design is written, present the two or three ways to build it in **a message of their own**,
and let them pick. Each approach carries the three lenses from `decision-lenses`: what the
mainstream does (with an honest evidence caliber), what it locks in across this repo's horizons, and
which one you would pick and why.

If nothing is genuinely open — one sensible way — say so and give the short design instead of
staging a fake menu (`decision-lenses` calls this **no-contest**).

## Size the work

Once you know what they want and they have picked an approach, say how big it is in plain words.
They can override.

| Size | The design artifact |
|------|---------------------|
| A small change | a short design: what you already covered together, written down |
| A project | the full written design (below) |

If it grows mid-task, stop, say so, and step up a size. If it is really several independent
projects, say so, agree an order, and brainstorm them one at a time.

## The written design

Write a plain document a capable builder could plan from without going back to the user. Cover:
intent and why; goals, non-goals, anti-goals; constraints; the approaches considered (what each
trades off, which was picked, why); the parts of the how the user decided; what is left to the
builder.

**Where it goes in this repo**: `docs/plans/<slug>/design.md` (the attachment when the plan earns
one — D28's plan shape). The slug directory is created if the topic is new, and the round plan itself
is `PLAN.md` authored by `writing-plans` next.

**Spec self-review** (before showing them): placeholder scan (TBD, TODO, vague requirements),
internal consistency (sections contradict, architecture disagrees with the features), scope check
(focused enough for one plan?), ambiguity check (a requirement readable two ways — pick one and
make it explicit). Fix what you find. For a project you may also dispatch a fresh reviewer with
`spec-review-prompt.md`; it returns Approved or Issues Found.

**Builder check** (for a project): dispatch a fresh subagent to read the design cold, as an engineer
who has never seen this codebase, and return its questions. Sort what it asks into: **answered
already** (put the answer in the document), **minor** (settle it yourself, mark it as your call),
**theirs** (only the user can answer, and it changes what gets built — bring those in one message,
most important first). Without a subagent tool, read the document as that builder yourself.

## Hard gate

**Nothing gets built until the user approves the design** — the short one for a small change, the
full one for a project. Building includes writing product code, scaffolding, installing
dependencies, creating crate/module structure, and invoking an implementation skill. Reading and
exploring are fine.

Two exceptions. If they opted out of the questions, the skill is done and the gate with it. A spike
they explicitly approved may be built; it stays labelled throwaway, and keeping what it produced is
a new request that comes back through this gate.

After the design is approved, the next step is `writing-plans` and no other skill.

## Rationalizations (anti-excuse)

| Excuse | Reality |
|--------|---------|
| "I'll offer a menu of what they might want" | Options steer. Ask them to describe it first. |
| "I'll fill in sensible defaults" | Fine — say them out loud. A default they never heard is one they could not reject. |
| "They answered my questions, so I'll write the doc" | Lay out the approaches first, in their own message (or the first message's short design when nothing was open). |
| "I should explain the process first" | Ask the question. The process shows itself. |
| "They said 'sounds good' to the idea" | Approval covers what you *showed* them. A design doc you have not written is not approved. |
| "The spike works, I'll keep building on it" | Keeping it is a new request. Back through the gate. |
| "The ask is too vague, I'll ask ten questions" | One at a time, and only the ones whose answers change the build. |

## Red Flags

- Building, scaffolding, or invoking an implementation skill before design approval.
- A question whose answer is already in `docs/` or a D-entry.
- Offering an option menu before you know *why* they want it.
- Writing a design doc that has no "approaches considered" section.
- Treating "sounds good" to an idea as approval of a document that does not exist yet.
- Asking permission for process steps (where a file goes, whether to read more).

## Verification (evidence)

- The design artifact exists at `docs/plans/<slug>/design.md` (or the user chose another path) and
  is quoted in the handoff.
- The approaches message named each approach's trade-off and which one was picked.
- Spec self-review ran and its fixes (or a clean pass) are recorded in the design's history.
- The user's approval of the design is in the conversation before any code file was created; the
  first product-code commit is after it.
- For a project: the builder-check questions were sorted into the three piles and the "theirs" pile
  was asked in one message.

## Relations

| Skill | Boundary |
|-------|----------|
| `think-before-act` | the decision gate for *whether to ask*; brainstorming is the full conversation when the ask is a new build |
| `decision-lenses` | the approach layout carries its three lenses by default |
| `writing-plans` | the next step after design approval — and the only one |
| `executing-plans` | runs a plan after it exists |
| `adjudication-walkthrough` | one-at-a-time *rulings on options*; brainstorming is the exploration *before* options are ripe |
