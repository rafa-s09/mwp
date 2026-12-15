---
kind: task
id: Task-261215-79he
status: open
blocked_reason:
size: M
plan_approved:
created: "2026-12-15"
depends_on: [Task-261215-vh29, Task-261215-c5kv, Task-261215-et3j]
modules: [appointments, ui]
reads: [customers, services]
specs: [SP-261215-say7]
decisions: [ADR-261215-8nmz, ADR-261215-hh6d]
refs: []
modifies_tests: []
external: []
---

# Task-261215-79he — Book an appointment

## Goal
Book a pet for one or more services at a free time. With this task, the app does its main job for the first time.

## Scope
- Includes: creating appointments and the *New appointment* screen
- Excludes: the list of the day (Task-261215-petr); cancelling and other status changes (Task-261215-1pbk)
- Changes rules: none; implements `appointments#FR-05`, `appointments#FR-06`, `appointments#FR-07`, `ui#FR-06`, which the modules describe as *planned*
- New dependencies: none

## Acceptance criteria
> Each criterion says how it is verified. Check it only with evidence in the closure.

- [ ] AC-1 [auto: TEST-261215-fb2z] A medium dog booked for bath and haircut becomes a `scheduled` appointment of 11250 cents and 105 minutes.
- [ ] AC-2 [auto: TEST-261215-nskg] An unknown pet, no service, and a time taken by another appointment are refused.
- [ ] AC-3 [auto: TEST-261215-j1mn] Changing the pet's size afterwards does not change the appointment's price and duration.
- [ ] AC-4 [manual] A booked time is no longer offered. Verify: book a pet, start another booking for the same date and check that the times that overlap are missing.
- [ ] AC-5 [manual] With no pet registered, the screen says so and points to *Customers*. Verify: open the screen with no data.
- [ ] AC-6 [regression] All TESTs of the modules in `modules:` pass.
- [ ] AC-7 [doc] In the affected modules, TESTs registered and *planned* marks of this task removed; `updated:` and changelog updated; SP-261215-say7 incorporated.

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
