---
kind: module
id: customers
type: domain
summary: "Owners and their pets."
code: ["src/customers/**"]
tests: ["tests/customers/**"]
specs: []
depends_on: []
updated: "2026-12-15"
---

# Customers

> Describe how the module behaves now, not how it will behave or how the code is written.
> Rule IDs are never renumbered or reused: tasks, SPECs and tests cite them as `module-id#FR-01`.
>
> A rule or function marked *planned* is agreed, but **is not in the code yet**. That is not a conflict between the code and this module: the task in the mark implements it and removes the mark.

## Functional rules
- **FR-01** *(planned: Task-261215-vh29)* An owner has a name and a phone with 8 to 15 digits; spaces and symbols typed in the phone are ignored.
- **FR-02** *(planned: Task-261215-vh29)* Two owners cannot have the same phone.
- **FR-03** *(planned: Task-261215-vh29)* A pet belongs to one existing owner and has a name, a species (dog or cat) and a size (small, medium or large).
- **FR-04** *(planned: Task-261215-vh29)* A pet can have notes of up to 500 characters.
- **FR-05** *(planned: Task-261215-eamd)* A pet that has any appointment, in any status, cannot be removed.
- **FR-06** *(planned: Task-261215-eamd)* Removing an owner also removes their pets; if one of them cannot be removed, nothing is removed.

## Contracts / interfaces
The fields are in the SPECs and, once the task is done, in the code's types. When a task creates a function, it replaces its ID in *Planned in* with `—`.

| Function | Result | Planned in |
|---|---|---|
| `saveOwner(owners, owner)` | The new list of owners, with the owner added or changed, or an error | Task-261215-vh29 |
| `savePet(pets, owners, pet)` | The new list of pets, with the pet added or changed, or an error | Task-261215-vh29 |
| `removePet(pets, petId, bookedPetIds)` | The new list of pets, or an error | Task-261215-eamd |
| `removeOwner(owners, pets, ownerId, bookedPetIds)` | The new lists of owners and pets, or an error | Task-261215-eamd |

## Tests
Each test enters this table with the task that creates it.

| ID | Covers | Scenario | File |
|---|---|---|---|

## Related decisions
- ADR-261215-8nmz — Business rules stay outside React

## Known pitfalls
- Compare phones only after removing spaces and symbols, or the same phone is accepted twice.
- When an owner is edited, their own phone is not a repeated phone.
- This module cannot import `appointments`, which already depends on it. It receives `bookedPetIds` from `ui`.

## Changelog
| Date | Task | Change |
|---|---|---|
| 2026-12-15 | — | Module defined, with its rules planned |
