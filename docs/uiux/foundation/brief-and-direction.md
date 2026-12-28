# Design brief and visual direction

Begin visible product work with the actual user journey. Appearance is
not an independent feature: a good design makes an action, reading task
or product decision easier without weakening its correctness.

## Establish the work

Record this compact brief in the issue or PR before substantially changing
a surface. A small refinement can use a few lines; a new surface or
redesign needs the complete brief. Read the existing implementation and
neighboring states first; ask only for missing decisions that would
materially change the result. Do not interrupt an already approved plan.

| Required brief field | What to decide |
| --- | --- |
| Task and audience | Who encounters the surface, what they know, the decision/action/reading outcome and its constraints. |
| Scope | Target routes or controls, new design vs refinement, existing behaviors preserved, explicit non-goals. |
| Surface type | Editor, SDK consumer, workspace operation, dashboard, documentation/reading, native or desktop host, public marketing. Different modes require different density and evidence. |
| Inputs and proof | Actual data, user-supplied copy, observable state, media rights, existing product screenshots or declared synthetic fixtures. List absent facts; never invent them. |
| Direction | Name the one composition or interaction choice that serves this particular task. Record why a routine template would be insufficient, or why a familiar convention is exactly right. |
| Constraints | Accepted token and state rules, platform/host architecture, locale and viewport requirements, input modality, performance and review scope. Note unchosen or pending brand decisions. |
| Acceptance | Main journey, contrasting failure/empty/loading case, applicable theme and accessibility cases, required target identity and accountable reviewers. |

If the request is only an audit, capture findings without redesigning or
altering behavior. For polish, keep the chosen layout, content, identity
and existing working behavior unless the user requests a change. Redesign
can change composition, not product facts or unrelated flows.

## Direction before decoration

Look at the task, existing interfaces and available material. Consider
two structurally distinct compositions when the answer is not already
obvious. Choose the one that best supports the user's most important
activity; note the tradeoff in one sentence. A design brief should explain
the hierarchy before mentioning visual flourishes.

Examples of surface-specific choices:

- An editing interface starts with the document, cursor and local editing
  controls; surrounding navigation should not compete for attention.
- A workspace record list starts with discoverable records and useful
  actions. Do not spend the first screen on a slogan.
- A public page starts with a truthful explanation of what Solace is
  intended to do and what is actually available. A mock is not evidence
  of a shipped feature.

Use [moodboard review](moodboard-and-material.md) when selecting meaningful
visual direction, not when fixing a routine bug. New brand direction
must follow the [pending brand brief](brand-brief.md). Existing accepted
[design-system rules](../../standards/design-system.md) retain authority.

## Build the smallest convincing example

For a new layout, prepare the first representative screen/state with real
or clearly identified synthetic material. Validate its main task, narrow
layout and failure state before spreading it to other routes. An approved
representative screen is a design reference, not qualification for every
screen or host. Record the exact direction and reusable decisions so
subsequent work can follow it.

This approach applies the product-specific composition and early brief
lessons from [the reference sources](../references/upstream-index.md),
not their prescribed themes or toolchains.
