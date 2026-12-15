---
kind: task
id: Task-261215-c5kv
status: open
blocked_reason:
size: M
plan_approved:
created: "2026-12-15"
depends_on: [Task-261215-hbw4]
modules: [services, ui]
reads: []
specs: [SP-261215-1kqy]
decisions: [ADR-261215-8nmz, ADR-261215-hh6d]
refs: []
modifies_tests: []
external: []
---

# Task-261215-c5kv — Show services and prices

## Goal
Give the front desk a price table, and give the other modules one place to calculate the price and the duration of a booking.

## Scope
- Includes: the catalog and the calculation of SP-261215-1kqy; the *Services* screen; the menu in the header
- Excludes: changing prices on the screen
- Changes rules:
  - `services#FR-01`: none → the shop offers bath, haircut and nail trim.
  - `services#FR-02`: none → the price and the duration of each service depend on the pet's size.
  - `services#FR-03`: none → the total of a booking adds the price and the duration of one or more different services; an empty or repeated choice is refused.
  - `services#FR-04`: none → bath and haircut together have a 10% discount on these two services.
  - `ui#FR-02`: none → the *Services* screen shows the price and the duration of each service for each size.
- New dependencies: none

## Acceptance criteria
> Each criterion says how it is verified. Check it only with evidence in the closure.

- [ ] AC-1 [auto: TEST-261215-2k59] Each service has the price and the duration of the SPEC for the three sizes.
- [ ] AC-2 [auto: TEST-261215-h4ke] The three examples of totals in the SPEC give the same total and duration.
- [ ] AC-3 [auto: TEST-261215-bavg] No service, or the same service twice, is refused.
- [ ] AC-4 [manual] The *Services* screen shows the table. Verify: open it from the menu, and check that a medium bath shows $55.00 and 45 minutes.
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
