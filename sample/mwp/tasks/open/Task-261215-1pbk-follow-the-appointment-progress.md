---
kind: task
id: Task-261215-1pbk
status: open
blocked_reason:
size: M
plan_approved:
created: "2026-12-15"
depends_on: [Task-261215-petr]
modules: [appointments, ui]
reads: []
specs: []
decisions: [ADR-261215-8nmz]
refs: []
modifies_tests: []
external: []
---

# Task-261215-1pbk — Follow the appointment progress

## Goal
Record what happened to each appointment: the pet arrived, the service finished, the owner cancelled or did not come. Cancelled times become free again.

## Scope
- Includes: the status changes below and their buttons in the agenda
- Excludes: undoing a status change
- Changes rules:
  - `appointments#FR-09`: none → the only status changes are the ones in the table below; `completed`, `cancelled` and `no_show` are final.
  - `appointments#FR-10`: none → `no_show` is possible only after the start time has passed.
  - `appointments#FR-11`: none → `cancelled` and `no_show` appointments do not occupy their time.
  - `ui#FR-08`: none → each appointment in the agenda offers only the status changes possible at that moment; *Cancel* and *Did not come* ask for confirmation.
- New dependencies: none

Add this table to the module, under `## States and transitions`:

| From | Event | To | Condition |
|---|---|---|---|
| `scheduled` | The pet arrives | `in_service` | — |
| `in_service` | The service is finished | `completed` | — |
| `scheduled` | The owner cancels | `cancelled` | — |
| `scheduled` | The pet does not come | `no_show` | FR-10 |

## Acceptance criteria
> Each criterion says how it is verified. Check it only with evidence in the closure.

- [ ] AC-1 [auto: TEST-261215-y28h] The four changes of the table are accepted, and every other combination of the five statuses is refused.
- [ ] AC-2 [auto: TEST-261215-2bb8] `no_show` is refused before the start time and at the exact start time, and accepted one minute later.
- [ ] AC-3 [auto: TEST-261215-xsdh] The time of a cancelled appointment can be booked again; the time of a completed one cannot.
- [ ] AC-4 [manual] The agenda offers the right buttons. Verify: start and finish one appointment and cancel another, checking the buttons at each step.
- [ ] AC-5 [regression] All TESTs of the modules in `modules:` pass.
- [ ] AC-6 [doc] Rules, transitions and TESTs registered in the affected modules; `updated:` and changelog updated.

## Plan
> M: optional. L: the agent fills it in and **stops** until a person sets `plan_approved:`.
> XL: as L, but the plan goes into a transient SPEC; cite it here and in `specs:`.

## Closure
> Filled in by the agent when finishing. Write `none` where nothing applies.

- **Done:**
- **Acceptance evidence:** <!-- one line per criterion: AC-N, command or check, result -->
- **Pending manual criteria:** <!-- when status is review: what a person must verify -->
- **TESTs created or changed:**
- **SPECs and ADRs:**
- **Modules read outside the manifest:**
- **Deviations from the plan:**
- **Suggested tasks:**
- **Replanning:** <!-- only when replanned: why the plan failed and the new tasks; mark each criterion not met `- [-] AC-N ... — failed: <reason>` -->
