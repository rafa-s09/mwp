---
kind: task
id: Task-261215-w96s
status: open
blocked_reason:
size: M
plan_approved:
created: "2026-12-15"
depends_on: [Task-261215-1pbk]
modules: [appointments, ui]
reads: []
specs: []
decisions: [ADR-261215-8nmz, ADR-261215-hh6d]
refs: []
modifies_tests: []
external: []
---

# Task-261215-w96s — Reschedule an appointment

## Goal
Move an appointment to another date or time without cancelling it and typing everything again.

## Scope
- Includes: changing the date and the time, from the agenda
- Excludes: changing the pet or the services; for that, cancel and book again
- Changes rules:
  - `appointments#FR-12`: none → only a `scheduled` appointment can be moved, and only to an available time; its own current time does not count as busy.
  - `appointments#FR-13`: none → a moved appointment keeps its services, price and duration.
  - `ui#FR-09`: none → *Reschedule* in the agenda shows only the available times, and is offered only for `scheduled` appointments.
- New dependencies: none

## Acceptance criteria
> Each criterion says how it is verified. Check it only with evidence in the closure.

- [ ] AC-1 [auto: TEST-261215-k81p] A 90-minute appointment at 10:00 can move to 10:30 on the same day, over its own time.
- [ ] AC-2 [auto: TEST-261215-d47x] Moving over another appointment, or moving one that is not `scheduled`, is refused and changes nothing.
- [ ] AC-3 [auto: TEST-261215-5kjr] After the move, only the date and the start are different.
- [ ] AC-4 [manual] The agenda follows the move. Verify: move an appointment to another day, and check that it left the first day and appears in the second.
- [ ] AC-5 [regression] All TESTs of the modules in `modules:` pass.
- [ ] AC-6 [doc] Rules and TESTs registered in the affected modules; `updated:` and changelog updated.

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
