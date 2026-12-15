---
kind: task
id: Task-261215-vh29
status: open
blocked_reason:
size: M
plan_approved:
created: "2026-12-15"
depends_on: [Task-261215-bg1t]
modules: [customers, ui]
reads: [storage]
specs: [SP-261215-s26p]
decisions: [ADR-261215-nddd, ADR-261215-8nmz, ADR-261215-hh6d]
refs: []
modifies_tests: []
external: []
---

# Task-261215-vh29 — Register owners and pets

## Goal
Register owners and their pets, so the shop can book for them. It is the first screen that saves data, so this task also connects the app to `storage`.

## Scope
- Includes: adding and editing owners and pets; loading the data when the app opens; saving after each change
- Excludes: removing owners and pets (Task-261215-eamd)
- Changes rules:
  - `customers#FR-01`: none → an owner has a name and a phone with 8 to 15 digits; spaces and symbols typed in the phone are ignored.
  - `customers#FR-02`: none → two owners cannot have the same phone.
  - `customers#FR-03`: none → a pet belongs to one existing owner and has a name, a species (dog or cat) and a size (small, medium or large).
  - `customers#FR-04`: none → a pet can have notes of up to 500 characters.
  - `ui#FR-03`: none → the *Customers* screen lists the owners by name with their pets, and adds and edits both.
  - `ui#FR-04`: none → the app loads the data when it opens and saves it after each change; if saving fails, it tells the person.
  - `ui#FR-05`: none → if the saved data cannot be loaded, the app shows a message, blocks changes and never saves over it.
  - `ui#NFR-01`: none → every field has a visible label, and every action can be done with the keyboard alone.
- New dependencies: none

## Acceptance criteria
> Each criterion says how it is verified. Check it only with evidence in the closure.

- [ ] AC-1 [auto: TEST-261215-y56g] The phone `(555) 010-1234` is kept as `5550101234`; an empty name and phones with 7 or 16 digits are refused.
- [ ] AC-2 [auto: TEST-261215-xryn] A phone that another owner has is refused, even with different symbols; saving an owner again with their own phone is accepted.
- [ ] AC-3 [auto: TEST-261215-0hsx] A pet without a name, with an unknown owner, species or size is refused. Use `parrot` as the unknown species.
- [ ] AC-4 [auto: TEST-261215-5nwz] Notes with 500 characters are accepted, and with 501 are refused.
- [ ] AC-5 [manual] The data survives a restart. Verify: using only the keyboard, add an owner and a pet, reload the page and check that both are there.
- [ ] AC-6 [manual] Broken data is kept. Verify: in the browser's developer tools, change the `pet-grooming` entry to `broken` and reload; the message appears, changes are blocked and the entry is still `broken`. Delete the entry to go back to normal.
- [ ] AC-7 [regression] All TESTs of the modules in `modules:` pass.
- [ ] AC-8 [doc] Rules and TESTs registered in the affected modules; `updated:` and changelog updated; SP-261215-s26p incorporated.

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
