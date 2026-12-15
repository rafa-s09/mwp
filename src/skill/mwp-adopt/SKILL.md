---
name: mwp-adopt
description: Create the MWP documentation (modules, SPECs, ADRs, PROJECT, glossary) of a project that already has source code, by reading that code. Use when asked to adopt or bootstrap MWP in an existing project, to generate modules from the code, or to document parts of the code no module covers yet. Warns about the token cost and waits for a yes before reading the code.
---

# Adopting MWP in an existing project

Reads the source code and writes what it shows in `mwp/`. Follow `mwp/constitution.md` and the `mwp` skill for everything not covered here.

## Before anything: warn and ask

**Do not open any source file until the person answers yes in this conversation.** A request to run this skill is not that yes: the person has not seen the cost yet.

1. Measure without reading: list the files with their sizes (`git ls-files`, or a folder listing that respects `.gitignore`). Leave out dependencies, generated and minified code, build output, lock files, binaries and data files.
2. Send the warning, in the person's language, with the real numbers:

   > **This can consume many tokens.** The project has about **N source files (X MB)**. Reading all of it takes at least **Y tokens** (about 4 characters per token), and the total will be higher, because the modules are also written and reviewed.
   >
   > I will only write in `mwp/`; no code or test changes. You can choose:
   > 1. **One part first** (recommended): the module you will change first, about Z tokens.
   > 2. **The main business rules**: the parts named A, B and C.
   > 3. **The whole project.**
   > 4. **Do not proceed.**
   >
   > Do you want to proceed, and with which option?

3. Stop and wait. Without a clear yes, do nothing. If no one can answer, do not start.

The yes covers only the chosen scope. If the work turns out much larger than the estimate, stop, say so with the new number and ask again.

## Ground rules

- **Write only in `mwp/`.** Never change code, tests or configuration.
- **Write what the code shows.** Every rule must be traceable to a file and line. What you deduce without proof is a question, not a rule.
- **A bug is not a rule.** If the code looks wrong, report it and ask which behavior is right.
- **Never invent a reason.** The code shows what was done, rarely why.
- **Never copy secrets or personal data** into a document. Do not open `.env` files, keys or data dumps; document the names of the settings, never their values.
- **Source code only.** Never decompile anything. A part that exists only in compiled form is reported as not documented.
- **Keep what exists.** Never overwrite a module, SPEC or ADR that is already there. If one disagrees with the code, report it and ask.

## 1. Prepare

1. If there is no `mwp/` folder, run `mwp init` in the project's root. Without the CLI, ask the person to install it.
2. Read the constitution, `mwp/map.md` and any existing module of the chosen scope.

## 2. Survey

Understand the shape without reading everything: README and docs, build and dependency files, entry points, database schema or migrations, routes, the folder tree and the test folders. Open other files only to confirm what a folder does.

Fill in `mwp/PROJECT.md` from what you found: stack, architecture and commands. Suggest values for the `{{placeholders}}` in `mwp/constitution.md`, but let the person decide: it holds their rules.

## 3. Propose the modules and stop

Draw the boundaries by **responsibility**, not by folder:

| Type | Holds |
|---|---|
| `domain` | Business rules and states. Rules live here |
| `ui` | Screens and components |
| `api` | Entry points: routes, commands, webhooks, workers, scheduled jobs |
| `infra` | Database, external services, files, deploy |
| `lib` | Shared code without business rules |

- Use as few modules as explain the system. `ui` and `api` cite domain rules (`orders#FR-02`) and never repeat them.
- Each source file belongs to one module at most. `depends_on:` comes from real imports.

Then create the task that covers the work, so each changelog has an ID to cite:

1. `mwp task new "Adopt MWP" --size L`, or `--size M` for a single module.
2. `modules:` lists every module to create, and *Includes* says that the task creates them.
3. The criteria are: each rule matches the code (`[manual]`, checked by a person), no file outside `mwp/` changed (`[manual]`, with the version control status as evidence) and `mwp lint` has no errors (`[doc]`). Remove the template's other criteria.
4. `## Plan` has one line per module, in order, the most important first: `- [ ] <id> (<type>): <responsibility>; code: <paths>; why it is separate`.

Show the plan to the person and **stop until they approve it**. For size L they set `plan_approved:`; never write it yourself. Meanwhile, hold it with `mwp task block <task ID> "waiting for plan approval"`. After the approval, run `mwp task start <task ID>`.

## 4. Document one module at a time

For each line of the plan, read that module's code and tests, and only those. Then write each thing where it belongs:

| Found in the code | Where it goes |
|---|---|
| Validation, calculation, permission, business condition | Module, **FR**: one observable behavior, with its limits and errors |
| Timeout, limit, retention or another number the code enforces | Module, **NFR** |
| Status field and what changes it | Module, *States and transitions* |
| Functions, endpoints or events other modules use | Module, *Contracts* |
| Workaround, `HACK`, `TODO`, surprising behavior | Module, *Known pitfalls* |
| API payload, file format, closed list or formula too big for the module | **SPEC**, durable, owned by the module |
| Entity fields | **SPEC** only for what the schema does not say (unit, meaning, limits); otherwise link to the schema |
| A choice whose reason is written in a doc, comment or commit | **ADR**, `proposed`, citing where the reason is. Only a person accepts it |
| A choice without a written reason | A question. No ADR |
| Domain term with a specific or ambiguous meaning | `mwp/glossary.md` |

- **Tests table:** register only tests whose name already starts with a `TEST-` ID. Keep a list of the others, with the rule each one covers, for the follow-up task. Never rename a test here.
- **Changelog:** one row, with the task ID and "Documented from the code".
- Leave no `{{placeholder}}`, and delete the sections that do not apply.

Before the next module:

1. Run `mwp map --write` and `mwp lint`, and fix the errors in the documents you wrote.
2. Check the module's line in `## Plan`. If the work stops, another session continues from the first unchecked line.
3. Ask the module's questions together, each with its file and line. Continue without the answers if you can, and leave the open ones for the report.

## 5. Finish

1. Reread each module against the code and confirm that every rule still points to a real file and line. Remove the ones that do not.
2. Fill in `## Closure` with the report below, and run `mwp task review <task ID>`. The person checks the rules; only then close the task.
3. Offer to create the follow-up tasks. Do not create them without a yes.

The report, also sent in the conversation:

- **Documented:** modules, SPECs and ADRs created, and the part of the code not covered.
- **Needs an answer:** each open question or conflict, with file and line.
- **Possible bugs:** file, line and why it looks wrong.
- **Rules without a test.**
- **Suggested tasks:** tagging the existing tests with `TEST-` IDs, with the list from step 4, and whatever else the answers require.
