---
name: mwp
description: Work in a project documented with MWP (Module Work Plan). Use when the project has a mwp/ folder, or when asked to create, plan, execute, review or close a task (Task-YYMMDD-xxxx), to write or update a module, a SPEC (SP-...) or an ADR, or to start MWP in a project. Explains how to load only the context a task needs, how to use the `mwp` CLI, what to do without it, and how to finish a task with evidence.
---

# MWP — Module Work Plan

`mwp/constitution.md` holds the project's rules: what to read, what is allowed, when to stop and when a task is done. Read it first. This skill only explains **how** to work; if the two disagree, the constitution wins.

Run `mwp --version` once. If the command does not exist, do by hand what the [last section](#without-the-cli) describes; the rules are the same.

## How MWP works

MWP keeps what a project knows in small linked documents, so an agent loads only what one task needs.

- **Module**: how the system behaves today. The single source of truth for its rules.
- **Task**: one change to the system. It lists what to read and write, and becomes history when closed.
- **SPEC**: exact details too big for a module or a task.
- **ADR**: a decision and its reason. People accept it; agents propose it.
- **Constitution**: the rules everyone follows.

The cycle: people structure the modules and delegate tasks; the agent executes one and closes it with evidence; a person reviews it. A problem found later becomes a new task, never an edit to an old one.

Where does a piece of information go? If it is true only during the change, in the task. If it stays true afterwards, in the module. If it explains why one option was chosen over another, in an ADR.

## Executing a task

When asked to execute `Task-261215-k7m3`:

1. **Load the context.** Run `mwp context <task ID>` and read what it lists:
   - *Read*: all of it.
   - *Read if the task touches what it covers*: judge by the title. An accepted ADR applies even if you did not open it, so open it when in doubt.
   - *MISSING*: stop and ask, unless the task says it creates that document.
2. **Start it.** `mwp task start <task ID>` holds the task and its modules. If it refuses, a dependency is not done or another task holds a module: report it and stop. Never work around it by editing `status:`.
3. **Create the branch** as the constitution's versioning section says, if the project uses version control.
4. **Plan, for L and XL.** Write the plan (L in `## Plan`, XL in a transient SPEC), run `mwp task block <task ID> "waiting for plan approval"` so the modules are free meanwhile, and stop. Once a person sets `plan_approved:`, run `mwp task start <task ID>` again. Never write that field yourself.
5. **Test first, for M and up.** Get each ID with `mwp next TEST`, write the test, and confirm it fails for the expected reason. For XS and S new tests are optional.
6. **Implement**, writing only what belongs to the task's `modules:`.
7. **Update the modules**: rules (remove the *planned* mark from each one the task implemented), `## Tests` table, `updated:` and a changelog row with the task ID. Anything still true after the task belongs in the module, not only in the task. Incorporate or archive the task's transient SPECs.
8. **Verify each criterion** and only then check it, `- [x]`:
   - `[auto: TEST-...]`: that test passes.
   - `[manual]`: follow its `Verify:` steps.
   - `[regression]`: every test of the modules in `modules:` passes.
   - `[doc]`: the modules and their changelogs show the change.
9. **Fill in `## Closure`.** `Acceptance evidence` needs one line per criterion, starting with its ID: the command and its result, or what you observed.
10. **Check the project.** Run `mwp map --write`, then `mwp lint`. Fix the errors your task caused; report the ones it did not cause. Read the warnings: a `{{placeholder}}` left in your documents is unfinished work.
11. **Close it.** `mwp task close <task ID>` checks the criteria, the evidence, the plan approval and the SPECs, and moves the file to `tasks/done/`. If it refuses, it lists what is missing and changes nothing. Make the last commit after this, so it includes the closed task.

A closed task is never edited. Rework is a new task that cites it in `refs:`.

### When you cannot finish

| Situation | What to do |
|---|---|
| A `[manual]` criterion needs a person | List it in the closure (`Pending manual criteria`, or `Notes` in the short template), run `mwp task review <task ID>` and stop. The modules stay held. When the person confirms, record it as evidence and close; if they send it back, run `mwp task start` |
| Something outside the task stops you | `mwp task block <task ID> "<reason>"` and report the error and what you tried. The modules are freed |
| The plan cannot reach the goal and a person agrees to replan | Mark each criterion not met `- [-] AC-N ... — failed: <reason>`, fill in `**Replanning:**` in the closure (add the line in the short template), and run `mwp task close <task ID> --replanned` |

## Creating a task

1. `mwp task new "<short title>" --size <XS|S|M|L|XL>` creates the file in `mwp/tasks/open/` and prints its path. Choose the size with the constitution's table; offer to split anything larger than XL.
2. Find the modules in `mwp/map.md`. List in `modules:` every module the task writes, and in `reads:` the ones it only needs to know. Add `depends_on:` for tasks that must be done first.
3. Fill in the goal, the scope and the criteria, and leave no `{{placeholder}}`:
   - **Changes rules**: name each rule and its old and new behavior. Without this, a task that contradicts a module makes the agent stop.
   - **Includes**: name the modules, SPECs or ADRs the task creates, so they are not taken for broken references.
   - **Criteria**: observable results that say how they are verified. "Works well" is not one.
4. Run `mwp context <task ID>`. If it lists too much to read, split the task.

In the short template, add any field of the full one that the task needs.

## Writing other documents

Copy the folder's `_template.md`; never edit the template itself.

| Document | File | ID |
|---|---|---|
| Module | `mwp/modules/<module-id>.md` | A kebab-case name that never changes |
| SPEC | `mwp/specs/<ID>-<short-title>.md` | `mwp next SP` |
| ADR | `mwp/decisions/<ID>-<short-title>.md` | `mwp next ADR` |

- **Module**: describes what the system does today. Run `mwp map --write` after creating one or changing its front matter. The maintainers own its rules: when documenting existing code, ask about any rule the code leaves unclear.
- **SPEC**: for exact details too big for a module or task, like an entity's fields or an API contract. If the code already defines them clearly, link to it instead. The owner is a module when durable, a task when transient.
- **ADR**: you write it as `proposed`; only a person sets `accepted`. When it replaces another, the old one stays `accepted` until then.

`mwp next` does not reserve the ID: create the document right away.

## Resources

Icons, images, design files and reference documents live in `mwp/content/` and are cited by path. If the app needs one at build or run time, copy it into the code's asset folder. List in the closure any resource the task adds.

## Starting MWP in a project

`mwp init [--name "<project name>"] [--agent <agents>]`, in the project's root folder, creates `AGENTS.md`, `mwp/` and the MWP skills. The skills go in `.claude/skills/` for `claude` and in `.agents/skills/` for `codex`, `cursor`, `copilot` and `other`; without `--agent`, in both.

It never overwrites a file. It ends with what is left to do, like connecting an existing `AGENTS.md` or `CLAUDE.md` to MWP: ask before editing those files.

Then, with the person, fill in `mwp/PROJECT.md`, `mwp/constitution.md` and the `description` in `mwp/PROJECT.manifest`. Document first only the module that will change first. If the project already has code, the `mwp-adopt` skill documents it. If it is still an idea, the `mwp-new` skill builds it with the person.

## Commands

Every command works from any subfolder, exits with an error code when it fails, and explains itself with `mwp help <command>`.

| Command | What it does |
|---|---|
| `mwp init [--name <name>] [--agent <agents>]` | Creates the MWP structure and installs the MWP skills in the current folder |
| `mwp next <Task\|SP\|ADR\|TEST>` | Prints an unused ID |
| `mwp context <task ID> [--json]` | Lists what to read for a task, and what is missing |
| `mwp locks [--json]` | Shows which task holds each module |
| `mwp map [--write \| --check]` | Prints, updates or checks the table in `mwp/map.md` |
| `mwp lint [--json]` | Checks IDs, fields, references, locks, closures and the map |
| `mwp task new <title> --size <size>` | Creates a task |
| `mwp task start <task ID>` | Starts or resumes a task and holds its modules |
| `mwp task block <task ID> <reason>` | Stops a task and frees its modules |
| `mwp task review <task ID>` | Waits for a person, keeping the modules held |
| `mwp task close <task ID> [--replanned]` | Checks the closure and moves the task to `tasks/done/` |

Locks are seen only inside the same copy of the project. Before working in another clone or worktree, confirm with the person that no one else is changing the same modules.

## Without the CLI

| Instead of | Do by hand |
|---|---|
| `mwp init` | Ask the person to install the CLI |
| `mwp next` | Make up an ID in the constitution's format and search the project to confirm it is unused |
| `mwp context` | Open each document the task's front matter cites. Then search `mwp/decisions/` for accepted ADRs, and `mwp/specs/` for active durable SPECs, of those modules; an ADR with `modules: []` applies to every task |
| `mwp locks` | Search `mwp/tasks/open/` for tasks with `status: in_progress` or `review`: they hold the modules in their `modules:` |
| `mwp map --write` | Rebuild the table between the markers from the modules' front matter, sorted by ID |
| `mwp lint` | Check your own documents against the constitution, and say in the closure that lint did not run |
| `mwp task new` | Copy `_template-task.md` (M and up) or `_template-task-s.md` (XS and S) |
| `mwp task start` | Check `depends_on:` and the held modules, then set `status: in_progress` |
| `mwp task block` | Set `status: blocked` and `blocked_reason:` |
| `mwp task review` | Set `status: review` |
| `mwp task close` | Check the constitution's definition of done, set the status and move the file to `mwp/tasks/done/` |

Files that start with `_` are templates: never treat them as tasks, modules, SPECs or ADRs.
