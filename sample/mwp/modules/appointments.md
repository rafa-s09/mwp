---
kind: module
id: appointments
type: domain
summary: "Opening hours, available times, bookings and their status."
code: ["src/appointments/**"]
tests: ["tests/appointments/**"]
specs: [SP-261215-hdvf]
depends_on: [customers, services]
updated: "2026-12-15"
---

# Appointments

> Describe how the module behaves now, not how it will behave or how the code is written.
> Rule IDs are never renumbered or reused: tasks, SPECs and tests cite them as `module-id#FR-01`.
>
> A rule or function marked *planned* is agreed, but **is not in the code yet**. That is not a conflict between the code and this module: the task in the mark implements it and removes the mark.

## Functional rules
- **FR-01** *(planned: Task-261215-et3j)* Appointments happen only during the opening hours, and must end by the closing time.
- **FR-02** *(planned: Task-261215-et3j)* Appointments start every 30 minutes, from the opening time.
- **FR-03** *(planned: Task-261215-et3j)* The shop serves one pet at a time; one appointment may start at the exact time another ends.
- **FR-04** *(planned: Task-261215-et3j)* A time that is not later than now is not available.
- **FR-05** *(planned: Task-261215-79he)* An appointment needs an existing pet, at least one service, and a date and time that are available at the moment it is confirmed.
- **FR-06** *(planned: Task-261215-79he)* The appointment keeps the price and the duration of the moment it was booked, even if the catalog or the pet's size changes later.
- **FR-07** *(planned: Task-261215-79he)* A new appointment starts as `scheduled`.
- **FR-08** *(planned: Task-261215-petr)* The agenda of a date lists all its appointments by start time; the expected total adds their prices, except the `cancelled` and `no_show` ones.
- **FR-09** *(planned: Task-261215-1pbk)* The only status changes are the ones in *States and transitions*; `completed`, `cancelled` and `no_show` are final.
- **FR-10** *(planned: Task-261215-1pbk)* `no_show` is possible only after the start time has passed.
- **FR-11** *(planned: Task-261215-1pbk)* `cancelled` and `no_show` appointments do not occupy their time.
- **FR-12** *(planned: Task-261215-w96s)* Only a `scheduled` appointment can be moved, and only to an available time; its own current time does not count as busy.
- **FR-13** *(planned: Task-261215-w96s)* A moved appointment keeps its services, price and duration.

## States and transitions
Planned in Task-261215-1pbk. A new appointment starts as `scheduled` (FR-07).

| From | Event | To | Condition |
|---|---|---|---|
| `scheduled` | The pet arrives | `in_service` | — |
| `in_service` | The service is finished | `completed` | — |
| `scheduled` | The owner cancels | `cancelled` | — |
| `scheduled` | The pet does not come | `no_show` | FR-10 |

## Contracts / interfaces
The fields are in the SPECs and, once the task is done, in the code's types. When a task creates a function, it replaces its ID in *Planned in* with `—`.

| Function | Result | Planned in |
|---|---|---|
| `availableTimes(date, durationMinutes, busyPeriods, now)` | The times an appointment can start, as in SP-261215-hdvf | Task-261215-et3j |
| `busyPeriods(appointments, date)` | The start and the end of each appointment that occupies time on the date | Task-261215-79he |
| `book(appointments, pets, newAppointment, now)` | The new list of appointments, or an error | Task-261215-79he |
| `dayAgenda(appointments, date)` | The appointments of the date, in order, and the expected total | Task-261215-petr |
| `changeStatus(appointments, id, status, now)` | The new list of appointments, or an error | Task-261215-1pbk |
| `reschedule(appointments, id, date, start, now)` | The new list of appointments, or an error | Task-261215-w96s |
| `bookedPetIds(appointments)` | The ID of each pet with an appointment in any status, once | Task-261215-eamd |

## Tests
Each test enters this table with the task that creates it.

| ID | Covers | Scenario | File |
|---|---|---|---|

## Related decisions
- ADR-261215-8nmz — Business rules stay outside React
- ADR-261215-hh6d — Local dates as text and money in cents

## Known pitfalls
- `new Date("2026-12-15")` is midnight in UTC, so it can give the wrong day of the week. Build the date from its parts.
- When rescheduling, take the appointment's own time out of the busy periods first, or it blocks itself.
- The available times change while the screen is open. Check the time again when the appointment is confirmed.

## Changelog
| Date | Task | Change |
|---|---|---|
| 2026-12-15 | — | Module defined, with its rules planned |
