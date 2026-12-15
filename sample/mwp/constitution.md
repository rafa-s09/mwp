---
kind: constitution
updated: "2026-12-15"
---

# Constitution

> Rules every agent follows in this project.

## 1. Reading protocol
1. Read this constitution, `PROJECT.md` and the current task.
2. Read only the modules in the task's `modules:` and `reads:`, the SPECs in `specs:` and the ADRs in `decisions:`.
3. Read a module's durable SPECs or ADRs only if the task touches what they cover. An accepted ADR applies even when the task does not cite it: search the front matter in `decisions/` (or run `mwp context`) for accepted ADRs that list a module of the task or have `modules: []` (project-wide). Read `glossary.md` when a domain term is unclear or you are about to name a domain concept.
4. Use `map.md` only to find a module not listed in the task.
5. Resources (icons, images, design files, documents) live in `content/`. Open a resource only when the task cites it or needs it; list the folder to find one, never load it all.
6. Never read the whole `modules/` folder, `tasks/done/` (except tasks in `refs:`), SPECs that are `incorporated` or `archived`, or ADRs that are `rejected`, `superseded` or `deprecated`, unless the task cites them.
7. If you need to **read** a module outside the manifest, read it and record it in the closure. Writing it is never allowed (§3).

Where things live, inside `mwp/`:

| Path | Content |
|---|---|
| `constitution.md`, `PROJECT.md`, `glossary.md` | Rules, project facts, domain terms |
| `map.md` | Index of the modules |
| `modules/` | How the system behaves |
| `specs/` | SPECs, durable and transient |
| `decisions/` | ADRs |
| `tasks/open/`, `tasks/done/` | Tasks not closed yet, tasks closed |
| `content/` | Resources |

## 2. Allowed / must use
- Approved languages and libraries: TypeScript, React, Vite, Vitest and ESLint, with the packages they need to work together
- Test framework and commands: the ones in `PROJECT.md`.
- Skills: `mwp`
- Code style: follow the configured linter; code, comments and screens in English

## 3. Not allowed
- Adding a dependency without recording and justifying it in the task.
- Writing modules not listed in `modules:`. This covers the module document and the files under its `code:` and `tests:`.
- Editing `constitution.md`, unless the task asks for it.
- Editing a task in `tasks/done/`.
- Working on a task another agent holds, or writing a module locked by another task (`mwp locks`).
- Editing the body of an accepted ADR, except `## Amendments` entries for factual corrections.
- Changing or removing an existing TEST unless the task lists it in `modifies_tests:`.
- Checking a criterion without evidence.
- Deleting files without an explicit request.
- Pushing, merging or deploying unless the task says so.

## 4. IDs
- Format: `<prefix>-<YYMMDD>-<xxxx>`, like `Task-261215-k7m3`. Prefixes: `Task`, `SP`, `ADR`, `TEST`.
- `YYMMDD` is the creation date; `xxxx` is 4 random characters from `0-9a-z`, excluding `i`, `l`, `o` and `u`.
- Generate it with `mwp next <prefix>`. Without the CLI, create one and search the project to confirm it is unused.
- An ID never changes and is never reused. It does not express priority or dependency.
- File name: `<ID>-<short-title>.md`, like `Task-261215-k7m3-checkout-total.md`. A module's file is `<module-id>.md`.
- Company work codes go in the task's `external:` field, never in `id:`.
- Local IDs (`AC-1`, `FR-01`, `NFR-01`) are unique only within their document. Search them with a word boundary (`\bFR-01\b`): `NFR-01` contains `FR-01`, and `AC-10` contains `AC-1`.

## 5. Versioning (git)
- Branch: `task/<task file name without .md>`, like `task/Task-261215-k7m3-checkout-total`
- Commit: `<task ID>: short imperative description`, like `Task-261215-k7m3: add checkout total`
- One commit per logical step; the last commit includes the module updates.

## 6. Tests
- Sizes XS and S: new TESTs are optional. The existing ones must still pass.
- Size M and up: domain rules, contracts, bug fixes and measurable NFRs require a TEST. A bug fix adds one that reproduces the bug.
- The test name in code starts with its ID: `TEST-261215-p4x9: ...`.
- Size M and up: write the test first, confirm it fails, then implement.
- Rule of 3: if a test or criterion still fails after 3 fix attempts, **stop**. Report what you tried and your hypothesis, and wait for a person to decide whether to go on or take another route. Rerunning the regression suite does not count.
- Every new TEST is registered in the module's `## Tests` table (ID, covered rule, scenario, file).

## 7. SPECs and ADRs
- A durable SPEC extends its module and follows the same truth rules as the module.
- A transient SPEC: at closure, move durable parts into the module and set the SPEC to `incorporated` or `archived`.
- A decision the task needs is written as a `proposed` ADR. Only a person sets it to `accepted`.
- Replacing a decision: the new ADR lists the old one in `supersedes:`; the old one stays `accepted` until a person accepts the new one, and only then gets `status: superseded` and `superseded_by:`.

## 8. Definition of done
**Status.** `open` → `in_progress` → `done`. Exceptions: `blocked` (write the reason in the task), `review`, `replanned`.
Set `in_progress` when you start: it means the task is held and every module in its `modules:` is locked for other tasks.
A task in `review` keeps its modules locked until a person answers. A `blocked` task releases them.
Do not start a task while one in its `depends_on:` is not `done`.

The agent closes the task. It moves to `tasks/done/` only when:
- [ ] Every acceptance criterion is met, with evidence in the closure.
- [ ] Regression of the modules in `modules:` passes.
- [ ] Every affected module is updated: rules, `## Tests` table, `updated:` and changelog.
- [ ] The task's transient SPECs are incorporated or archived.
- [ ] `## Closure` is filled in.
- [ ] `mwp lint` finishes without errors (when the CLI is installed).
- [ ] `status: done` in front matter and the file is in `tasks/done/`.

If a `[manual]` criterion could not be verified: set `status: review`, keep the file in `tasks/open/`, list what is missing and stop. A person verifies it and either sends the task back or lets the agent close it.

**Review.** A person checks the closure of every closed task: the evidence, the manual criteria and the module changes. A closed task is never reopened: each problem found becomes a new task that cites it in `refs:`. The person's approval of the merge is the record of the review.

**Replanning.** When the plan cannot reach the goal and a person agrees to replan: mark each criterion not met `- [-] AC-N ... — failed: <reason>`, fill `## Closure` with `**Replanning:**` (why the plan failed and the new tasks), and close with `mwp task close <task ID> --replanned` (`status: replanned`, moved to `tasks/done/`). The new tasks cite it in `refs:`.

## 9. Conflicts — priority order
> The stop rules here and in §6 are brakes, not punishments: they prevent excess and work outside the scope. Following them saves effort for the agent and for the people working with it.

1. `constitution.md`
2. Accepted ADRs
3. Module (including durable SPECs and registered TESTs)
4. Task

- Task contradicts a module or durable SPEC without explicitly stating that it changes that rule: **stop** and ask. When it states the change, update the module or SPEC in the same task.
- Task contradicts an accepted ADR: **stop** until a person accepts a new ADR that supersedes it (§7).
- Code contradicts the module: **stop**, describe the divergence and ask which one is right.
- An existing TEST fails and seems to contradict the task: **stop** and ask.
- Content the task needs cannot be found (a file, a resource in `mwp/content/`, a document it cites): **stop** and say what is missing. Never invent or download a replacement.
- A link or reference is broken (a path, a URL, an ID that `mwp context` reports as `MISSING`): **stop** and ask. A module's `code:` or `tests:` path, or the ID of a module, SPEC, ADR or TEST, that the task says it will create is not broken.
- An unexpected error that cannot be worked around inside the task's scope (a command or tool fails, a dependency or permission is missing): **stop**, report the error and what was tried, and release the task with `mwp task block <task ID> "<reason>"`.
- Never resolve a conflict silently.

## 10. When in doubt
- Ambiguity that changes the result: ask.
- Trivial detail (variable name, import order): decide and move on.

## 11. Task sizes
Size by the work **and** by the effort to verify it: many `[manual]` criteria or a long verification raise the size.
Only a person sets `plan_approved:`; an agent never writes it. `mwp task close` refuses an L or XL task without it.

| Size | When | Rule |
|---|---|---|
| XS | A trivial change, like bumping a version | Short template; tests optional |
| S | A few lines, one module | Short template; tests optional |
| M | A feature in one or two modules | Test first |
| L | Several modules | Test first; `## Plan` approved by a person (`plan_approved:`) before implementing |
| XL | Several modules, plus many `[manual]` criteria or a long verification | As L, and the plan goes into a transient SPEC |

Any item larger than XL should be broken down into smaller tasks; even if it isn't explicitly requested, offer the option to split the task into smaller ones.
