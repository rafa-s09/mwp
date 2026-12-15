---
kind: task
id: Task-261215-eamd
status: open
blocked_reason:
size: L
plan_approved:          # name and date, written by a person, never by an agent
created: "2026-12-15"
depends_on: [Task-261215-1pbk]
modules: [appointments, customers, ui]
reads: []
specs: []
decisions: [ADR-261215-8nmz]
refs: []
modifies_tests: []
external: []
---

# Task-261215-eamd — Remove owners and pets

## Goal
Remove registrations made by mistake, without losing the history of pets that were already booked. It changes three modules, so the plan needs a person's approval.

## Scope
- Includes: removing a pet; removing an owner together with their pets
- Excludes: removing appointments; undoing a removal
- Changes rules:
  - `customers#FR-05`: none → a pet that has any appointment, in any status, cannot be removed.
  - `customers#FR-06`: none → removing an owner also removes their pets; if one of them cannot be removed, nothing is removed.
  - `ui#FR-10`: none → removing asks for confirmation and names what will be removed; when it is not possible, the screen says why.
- New dependencies: none

`customers` cannot import `appointments`, which already depends on it. `appointments` offers a function that lists the pets with appointments, and `ui` passes the result to `customers`.

## Acceptance criteria
> Each criterion says how it is verified. Check it only with evidence in the closure.

- [ ] AC-1 [auto: TEST-261215-q33r] A pet without appointments is removed; a pet whose only appointment is `cancelled` is not.
- [ ] AC-2 [auto: TEST-261215-2c72] An owner with two pets without appointments is removed with both.
- [ ] AC-3 [auto: TEST-261215-axs7] If one of the two pets has an appointment, the owner and both pets stay.
- [ ] AC-4 [auto: TEST-261215-4mbf] The function of `appointments` lists each pet with appointments once, whatever their status.
- [ ] AC-5 [manual] The screen confirms and explains. Verify: cancel a removal, confirm another, and try to remove an owner whose pet has an appointment.
- [ ] AC-6 [regression] All TESTs of the modules in `modules:` pass.
- [ ] AC-7 [doc] Rules, contracts and TESTs registered in the affected modules; `updated:` and changelog updated.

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
