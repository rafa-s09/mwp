---
kind: task
id: Task-261215-e8ky
status: open
size: S
created: "2026-12-15"
depends_on: [Task-261215-vh29]
modules: [customers, ui]
refs: [Task-261215-vh29]
---

# Task-261215-e8ky — Accept rabbits

## Goal
The shop will also groom rabbits. `customers#FR-03`: the species is dog or cat → the species is dog, cat or rabbit. Prices and durations still depend only on the size.

## Acceptance criteria
- [ ] AC-1 [auto: TEST-261215-ejn5] A pet with the species `rabbit` is accepted, and `parrot` is still refused.
- [ ] AC-2 [manual] The *Customers* screen offers the new species. Verify: add a rabbit, reload the page and check that it is there.
- [ ] AC-3 [regression] All TESTs of the modules in `modules:` pass.
- [ ] AC-4 [doc] `customers#FR-03`, the `## Tests` table, `updated:` and the changelog updated.

## Closure
- **Done:**
- **Acceptance evidence:** <!-- one line per criterion: AC-N, command or check, result -->
- **Notes:** <!-- pending criteria, deviations, modules read outside the manifest, suggested tasks; or none -->
