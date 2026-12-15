---
kind: task
id: Task-261215-et3j
status: open
blocked_reason:
size: M
plan_approved:
created: "2026-12-15"
depends_on: [Task-261215-hbw4]
modules: [appointments]
reads: []
specs: [SP-261215-hdvf]
decisions: [ADR-261215-8nmz, ADR-261215-hh6d]
refs: []
modifies_tests: []
external: []
---

# Task-261215-et3j — Find available times

## Goal
Find the times a new appointment can start on a date. This is the heart of the schedule, so it is done and tested before any screen.

## Scope
- Includes: the opening hours and the function described in SP-261215-hdvf
- Excludes: the appointments themselves; the function receives the busy periods as a list
- Changes rules:
  - `appointments#FR-01`: none → appointments happen only during the opening hours, and must end by the closing time.
  - `appointments#FR-02`: none → appointments start every 30 minutes, from the opening time.
  - `appointments#FR-03`: none → the shop serves one pet at a time; one appointment may start at the exact time another ends.
  - `appointments#FR-04`: none → a time that is not later than now is not available.
- New dependencies: none

## Acceptance criteria
> Each criterion says how it is verified. Check it only with evidence in the closure.

- [ ] AC-1 [auto: TEST-261215-zsa9] Saturday and Sunday give the results of the SPEC's examples.
- [ ] AC-2 [auto: TEST-261215-xbpn] The Tuesday with a busy period gives the 12 times of the SPEC's example, including the one that starts when the busy period ends.
- [ ] AC-3 [auto: TEST-261215-dtb1] With the current time at 16:00, the same day offers only 16:30 and 17:00 for 45 minutes, and the day before offers nothing.
- [ ] AC-4 [regression] All TESTs of the modules in `modules:` pass.
- [ ] AC-5 [doc] Rules and TESTs registered in the affected modules; `updated:` and changelog updated.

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
