# Delivery-review team (orchestration intent, host-neutral)

> A team is an orchestration intent, not a host file format. The main session is the lead; there is
> no separate lead role. Members below are existing roles. Discipline follows `expert-panel-review`.

## When

Before a change is merged or a batch is closed — anything that claims "done".

## Members

- `code-reviewer` — five-axis review of the diff (read-only)
- `evidence-critic` — challenges every claim that lacks file:line (read-only)
- the owning implementation role — answers findings, does not review its own work

## Discipline

- Independence first: each member concludes alone, then the lead merges.
- Disagreements are kept and listed, never smoothed into a consensus sentence.
- The lead merges findings but does not cast the review verdict.
