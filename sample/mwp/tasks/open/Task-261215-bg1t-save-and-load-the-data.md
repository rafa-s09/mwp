---
kind: task
id: Task-261215-bg1t
status: open
blocked_reason:
size: M
plan_approved:
created: "2026-12-15"
depends_on: [Task-261215-hbw4]
modules: [storage]
reads: []
specs: [SP-261215-66fe]
decisions: [ADR-261215-nddd, ADR-261215-8nmz]
refs: []
modifies_tests: []
external: []
---

# Task-261215-bg1t — Save and load the data

## Goal
Keep the data in the browser, so it is still there after a restart. This task has no screen: the next ones use these functions.

## Scope
- Includes: the functions to save and load, in the format of SP-261215-66fe
- Excludes: the fields inside owners, pets and appointments; the backup file
- Changes rules:
  - `storage#FR-01`: none → saving writes all the data as one JSON text, and loading returns the same data.
  - `storage#FR-02`: none → when nothing was saved yet, loading returns the default data.
  - `storage#FR-03`: none → when the saved content is invalid or has an unknown version, loading returns the error and leaves the content untouched.
  - `storage#FR-04`: none → when the browser refuses to save, for lack of space for example, saving returns an error instead of failing in silence.
- New dependencies: none. The functions receive the browser's storage as an argument, so the tests use a simple replacement

## Acceptance criteria
> Each criterion says how it is verified. Check it only with evidence in the closure.

- [ ] AC-1 [auto: TEST-261215-zxda] Data that is saved and then loaded comes back equal.
- [ ] AC-2 [auto: TEST-261215-qwt9] With nothing saved, loading returns version 1 and three empty lists.
- [ ] AC-3 [auto: TEST-261215-092w] Broken JSON and a missing list return `invalid`, version 2 returns `unknown_version`, and in all three the saved text does not change.
- [ ] AC-4 [auto: TEST-261215-k761] When the storage throws an error on saving, the function returns an error.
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
