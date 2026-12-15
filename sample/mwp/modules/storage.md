---
kind: module
id: storage
type: infra
summary: "Saves and loads all the data in the browser."
code: ["src/storage/**"]
tests: ["tests/storage/**"]
specs: [SP-261215-66fe]
depends_on: []
updated: "2026-12-15"
---

# Storage

> Describe how the module behaves now, not how it will behave or how the code is written.
> Rule IDs are never renumbered or reused: tasks, SPECs and tests cite them as `module-id#FR-01`.
>
> A rule or function marked *planned* is agreed, but **is not in the code yet**. That is not a conflict between the code and this module: the task in the mark implements it and removes the mark.

## Functional rules
- **FR-01** *(planned: Task-261215-bg1t)* Saving writes all the data as one JSON text, and loading returns the same data.
- **FR-02** *(planned: Task-261215-bg1t)* When nothing was saved yet, loading returns the default data.
- **FR-03** *(planned: Task-261215-bg1t)* When the saved content is invalid or has an unknown version, loading returns the error and leaves the content untouched.
- **FR-04** *(planned: Task-261215-bg1t)* When the browser refuses to save, for lack of space for example, saving returns an error instead of failing in silence.
- **FR-05** *(planned: Task-261215-e85c)* The backup file has the name and the content defined in SP-261215-66fe.
- **FR-06** *(planned: Task-261215-e85c)* Restoring replaces all the data; a file that is invalid or has an unknown version is refused and changes nothing.

## Contracts / interfaces
The fields are in the SPECs and, once the task is done, in the code's types. When a task creates a function, it replaces its ID in *Planned in* with `—`.

| Function | Result | Planned in |
|---|---|---|
| `loadData(browserStorage)` | The data, or the error `invalid` or `unknown_version` | Task-261215-bg1t |
| `saveData(browserStorage, data)` | Success, or an error | Task-261215-bg1t |
| `createBackup(data, date)` | The name and the content of the backup file | Task-261215-e85c |
| `readBackup(text)` | The data in the file, or the error `invalid` or `unknown_version`; saves nothing | Task-261215-e85c |

## Tests
Each test enters this table with the task that creates it.

| ID | Covers | Scenario | File |
|---|---|---|---|

## Related decisions
- ADR-261215-nddd — Save the data in localStorage

## Known pitfalls
- After a loading error, saving would erase data that might still be recovered. `ui` must block changes (`ui#FR-05`).
- Clearing the browser's data erases the schedule. The backup file is the only copy.
- With the app open in two tabs, the last one to save overwrites the other.

## Changelog
| Date | Task | Change |
|---|---|---|
| 2026-12-15 | — | Module defined, with its rules planned |
