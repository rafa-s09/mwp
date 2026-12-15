---
kind: task
id: Task-261215-e85c
status: open
blocked_reason:
size: M
plan_approved:
created: "2026-12-15"
depends_on: [Task-261215-vh29]
modules: [storage, ui]
reads: []
specs: [SP-261215-66fe]
decisions: [ADR-261215-nddd]
refs: []
modifies_tests: []
external: []
---

# Task-261215-e85c — Export and restore a backup

## Goal
The data lives in one browser, and clearing it erases everything. Let the person save a copy in a file and restore it later.

## Scope
- Includes: the *Backup* screen, with *Export* and *Restore*
- Excludes: automatic backups; joining a backup with the current data
- Changes rules:
  - `storage#FR-05`: none → the backup file has the name and the content defined in SP-261215-66fe.
  - `storage#FR-06`: none → restoring replaces all the data; a file that is invalid or has an unknown version is refused and changes nothing.
  - `ui#FR-11`: none → before restoring, the app shows how many owners, pets and appointments the file has and asks for confirmation.
- New dependencies: none

## Acceptance criteria
> Each criterion says how it is verified. Check it only with evidence in the closure.

- [ ] AC-1 [auto: TEST-261215-bbjv] A backup that is exported and then restored gives back the same data, and its name has the date received.
- [ ] AC-2 [auto: TEST-261215-c64z] A file that is not JSON, lacks a list or has version 2 is refused with the right error, and the saved data stays the same.
- [ ] AC-3 [manual] The whole cycle works. Verify: export, add an owner, restore the file, check the numbers shown, confirm, and check that the new owner is gone.
- [ ] AC-4 [manual] *Restore* also works when the saved data cannot be loaded. Verify: change the `pet-grooming` entry to `broken`, reload and restore the file.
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
