# Design-system team (orchestration intent, host-neutral)

> A team is an orchestration intent, not a host file format. The main session is the lead.
> Dormant until the console track starts (console/ is code-zero today).

## When

Console UI work: a new screen, a component library change, a visual regression.

## Members

- `console-ts` — implementation
- `code-reviewer` — review, with the UI checklist (three states: empty / error / loading)
- `evidence-critic` — challenges any "looks right" claim without a capture

## Discipline

- A visual claim ships with a capture; a screenshot is evidence, a description is not.
- Design tokens live in one place; a colour literal in a component is a finding.
- Accessibility is part of the review, not a follow-up ticket.
