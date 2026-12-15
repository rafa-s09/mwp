---
kind: task
id: Task-261215-petr
status: open
blocked_reason:
size: M
plan_approved:
created: "2026-12-15"
depends_on: [Task-261215-79he]
modules: [appointments, ui]
reads: [customers, services]
specs: []
decisions: [ADR-261215-8nmz, ADR-261215-hh6d]
refs: []
modifies_tests: []
external: []
---

# Task-261215-petr — Show the day agenda

## Goal
Show the appointments of one day, so the front desk knows who comes next and how much the day should bring in. It becomes the app's first screen.

## Scope
- Includes: the *Agenda* screen, with the previous day, the next day and today
- Excludes: week and month views; buttons to change the status (Task-261215-1pbk)
- Changes rules:
  - `appointments#FR-08`: none → the agenda of a date lists all its appointments by start time; the expected total adds their prices, except the `cancelled` and `no_show` ones.
  - `ui#FR-07`: none → the app opens on the *Agenda* of today; each appointment shows the time, the pet and its notes, the owner and phone, the services, the price and the status.
- New dependencies: none

## Acceptance criteria
> Each criterion says how it is verified. Check it only with evidence in the closure.

- [ ] AC-1 [auto: TEST-261215-ytf0] Appointments saved out of order are listed by start time, and the ones from other dates are left out.
- [ ] AC-2 [auto: TEST-261215-b2yp] The expected total ignores the `cancelled` and `no_show` appointments, which stay in the list.
- [ ] AC-3 [manual] The agenda shows all the information. Verify: book two appointments on the next open day, go to that day and check each item of `ui#FR-07` and the total.
- [ ] AC-4 [manual] An empty day says that there are no appointments. Verify: go to a Sunday.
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
