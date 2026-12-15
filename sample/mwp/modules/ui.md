---
kind: module
id: ui
type: ui
summary: "Screens, navigation and the data shown on them."
code: ["src/ui/**", "src/App.tsx", "src/main.tsx", "index.html"]
tests: ["tests/ui/**"]
specs: []
depends_on: [appointments, customers, services, storage]
updated: "2026-12-15"
---

# User interface

> Describe how the module behaves now, not how it will behave or how the code is written.
> Rule IDs are never renumbered or reused: tasks, SPECs and tests cite them as `module-id#FR-01`.
>
> A rule or function marked *planned* is agreed, but **is not in the code yet**. That is not a conflict between the code and this module: the task in the mark implements it and removes the mark.

## Functional rules
- **FR-01** *(planned: Task-261215-hbw4)* Every screen shows a header with the logo and the name "Bubbles & Paws".
- **FR-02** *(planned: Task-261215-c5kv)* The *Services* screen shows the price and the duration of each service for each size.
- **FR-03** *(planned: Task-261215-vh29)* The *Customers* screen lists the owners by name with their pets, and adds and edits both.
- **FR-04** *(planned: Task-261215-vh29)* The app loads the data when it opens and saves it after each change; if saving fails, it tells the person.
- **FR-05** *(planned: Task-261215-vh29)* If the saved data cannot be loaded, the app shows a message, blocks changes and never saves over it.
- **FR-06** *(planned: Task-261215-79he)* The *New appointment* screen shows the total price, the duration and only the available times for the chosen pet, services and date.
- **FR-07** *(planned: Task-261215-petr)* The app opens on the *Agenda* of today; each appointment shows the time, the pet and its notes, the owner and phone, the services, the price and the status.
- **FR-08** *(planned: Task-261215-1pbk)* Each appointment in the agenda offers only the status changes possible at that moment; *Cancel* and *Did not come* ask for confirmation.
- **FR-09** *(planned: Task-261215-w96s)* *Reschedule* in the agenda shows only the available times, and is offered only for `scheduled` appointments.
- **FR-10** *(planned: Task-261215-eamd)* Removing asks for confirmation and names what will be removed; when it is not possible, the screen says why.
- **FR-11** *(planned: Task-261215-e85c)* Before restoring, the app shows how many owners, pets and appointments the file has and asks for confirmation.

## Non-functional rules
- **NFR-01** *(planned: Task-261215-vh29)* Every field has a visible label, and every action can be done with the keyboard alone.

## Tests
Each test enters this table with the task that creates it.

| ID | Covers | Scenario | File |
|---|---|---|---|

## Related decisions
- ADR-261215-5gpq — React app that runs only in the browser
- ADR-261215-8nmz — Business rules stay outside React
- ADR-261215-hh6d — Local dates as text and money in cents

## Known pitfalls
- The rules belong to the domain modules. A screen calls their functions and never repeats a rule.
- The address is opened again on each reload, so the app always goes back to its first screen.

## Changelog
| Date | Task | Change |
|---|---|---|
| 2026-12-15 | — | Module defined, with its rules planned |
