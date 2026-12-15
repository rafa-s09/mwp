---
kind: module
id: services
type: domain
summary: "Services offered, with price and duration by pet size."
code: ["src/services/**"]
tests: ["tests/services/**"]
specs: [SP-261215-1kqy]
depends_on: []
updated: "2026-12-15"
---

# Services

> Describe how the module behaves now, not how it will behave or how the code is written.
> Rule IDs are never renumbered or reused: tasks, SPECs and tests cite them as `module-id#FR-01`.
>
> A rule or function marked *planned* is agreed, but **is not in the code yet**. That is not a conflict between the code and this module: the task in the mark implements it and removes the mark.

## Functional rules
- **FR-01** *(planned: Task-261215-c5kv)* The shop offers bath, haircut and nail trim.
- **FR-02** *(planned: Task-261215-c5kv)* The price and the duration of each service depend on the pet's size.
- **FR-03** *(planned: Task-261215-c5kv)* The total of a booking adds the price and the duration of one or more different services; an empty or repeated choice is refused.
- **FR-04** *(planned: Task-261215-c5kv)* Bath and haircut together have a 10% discount on these two services.

## Contracts / interfaces
The fields are in the SPECs and, once the task is done, in the code's types. When a task creates a function, it replaces its ID in *Planned in* with `—`.

| Function | Result | Planned in |
|---|---|---|
| `SERVICES` | The catalog: each service with its name, prices and durations, as in SP-261215-1kqy | Task-261215-c5kv |
| `quote(services, size)` | The total price in cents and the total duration in minutes, or an error | Task-261215-c5kv |

## Tests
Each test enters this table with the task that creates it.

| ID | Covers | Scenario | File |
|---|---|---|---|

## Related decisions
- ADR-261215-8nmz — Business rules stay outside React
- ADR-261215-hh6d — Local dates as text and money in cents

## Known pitfalls
- The discount covers only bath and haircut. With a nail trim in the booking, do not apply it to the whole total.
- A new price must not change appointments already booked: each one keeps its own (`appointments#FR-06`).

## Changelog
| Date | Task | Change |
|---|---|---|
| 2026-12-15 | — | Module defined, with its rules planned |
